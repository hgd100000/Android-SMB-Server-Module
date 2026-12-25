use crate::{App, Result};
use std::ffi::{CString, OsStr};
use std::fs;
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

const LOWER_ROOT: &str = "/data/media/0";
const FUSE_ROOT: &str = "/storage/emulated/0";
const TEMP_PREFIX: &str = ".smbctl-refresh-";
const FUSE_SUPER_MAGIC: u64 = 0x65735546;

static SEQUENCE: AtomicU64 = AtomicU64::new(1);

/// MediaProvider's FUSE cache behavior is the reason for the refresh
/// workaround. Older Android releases may mount emulated storage through
/// sdcardfs or another filesystem; those mounts must not receive
/// FUSE-specific rename/unlink workarounds. Callers cache this result for the
/// lifetime of their watcher to avoid repeated `statfs` calls on hot paths.
pub fn supported() -> bool {
    if !Path::new(FUSE_ROOT).is_dir() {
        return false;
    }
    let Ok(path) = CString::new(FUSE_ROOT) else {
        return false;
    };
    let mut stat = std::mem::MaybeUninit::<libc::statfs>::uninit();
    let result = unsafe { libc::statfs(path.as_ptr(), stat.as_mut_ptr()) };
    result == 0 && unsafe { stat.assume_init() }.f_type == FUSE_SUPER_MAGIC
}

pub(crate) fn is_temp_name(name: &OsStr) -> bool {
    name.as_bytes().starts_with(TEMP_PREFIX.as_bytes())
}

/// Android's MediaProvider FUSE layer can cache a visible file as size 0 when
/// Samba writes directly to the lower f2fs directory. The cache is path-based:
/// a lower hardlink provides a fresh path to the same inode, and renaming it
/// back through FUSE updates the cached attributes without a missing window.
pub(crate) fn refresh_path(
    lower_final: &Path,
    only_if_stale: bool,
    fuse_supported: bool,
) -> Result<bool> {
    if !fuse_supported {
        return Ok(false);
    }
    let relative = match lower_final.strip_prefix(LOWER_ROOT) {
        Ok(relative) if !relative.as_os_str().is_empty() => relative,
        _ => return Ok(false),
    };
    let lower_meta = match fs::symlink_metadata(lower_final) {
        Ok(meta) => meta,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error.into()),
    };
    if !lower_meta.is_file() {
        return Ok(false);
    }

    if only_if_stale {
        let fuse_final = Path::new(FUSE_ROOT).join(relative);
        match fs::symlink_metadata(&fuse_final) {
            Ok(meta) if meta.len() == lower_meta.len() && meta.is_file() => return Ok(false),
            _ => {}
        }
    }

    let sequence = SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let temp_name = format!("{TEMP_PREFIX}{}-{sequence}", std::process::id());
    let Some(lower_parent) = lower_final.parent() else {
        return Ok(false);
    };
    let fuse_final = Path::new(FUSE_ROOT).join(relative);
    let Some(fuse_parent) = fuse_final.parent() else {
        return Ok(false);
    };
    let lower_temp = lower_parent.join(&temp_name);
    let fuse_temp = fuse_parent.join(&temp_name);

    // Keep the final name present at all times. A lower hardlink provides a
    // second path to the same inode; replacing the final FUSE path with it
    // refreshes the cached attributes without a disappearing-file window.
    fs::hard_link(lower_final, &lower_temp)?;
    let rename = fs::rename(&fuse_temp, &fuse_final);
    let _ = fs::remove_file(&lower_temp);
    rename?;
    Ok(true)
}

/// Remove a FUSE ghost left after SMB deleted the lower-level file.
/// Android's MediaProvider returns ERANGE when unlinking the ghost directly;
/// recreating an empty lower placeholder under the same name makes the FUSE
/// unlink succeed and removes both views. The placeholder is read-only-open
/// with O_EXCL so it never truncates a concurrently recreated file.
pub(crate) fn clear_deleted_path(lower: &Path, fuse_supported: bool) -> Result<bool> {
    if !fuse_supported {
        return Ok(false);
    }
    let Ok(relative) = lower.strip_prefix(LOWER_ROOT) else {
        return Ok(false);
    };
    let fuse = Path::new(FUSE_ROOT).join(relative);
    match fs::symlink_metadata(lower) {
        Ok(_) => return Ok(false),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }
    match fs::symlink_metadata(&fuse) {
        Ok(meta) if meta.is_dir() => return Ok(false),
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error.into()),
    }
    let c = CString::new(lower.as_os_str().as_bytes())?;
    let fd = unsafe {
        libc::open(
            c.as_ptr(),
            libc::O_RDONLY | libc::O_CREAT | libc::O_EXCL | libc::O_CLOEXEC,
            0o666,
        )
    };
    if fd < 0 {
        let error = io::Error::last_os_error();
        return if error.kind() == io::ErrorKind::AlreadyExists {
            Ok(false)
        } else {
            Err(error.into())
        };
    }
    unsafe {
        libc::close(fd);
    }
    if let Err(error) = fs::remove_file(&fuse) {
        if let Ok(meta) = fs::symlink_metadata(lower) {
            if meta.is_file() && meta.len() == 0 {
                let _ = fs::remove_file(lower);
            }
        }
        return Err(error.into());
    }
    Ok(true)
}

/// Repair root-level files that were already stale before this watcher
/// existed (for example, files cached as size 0 by an older module version).
pub fn refresh_existing_root(a: &App, fuse_supported: bool) {
    if !fuse_supported {
        return;
    }
    let entries = match fs::read_dir(LOWER_ROOT) {
        Ok(entries) => entries,
        Err(error) => {
            a.log(&format!("FUSE 根目录扫描失败：{error}"));
            return;
        }
    };
    let mut refreshed = 0usize;
    for entry in entries.flatten() {
        let name = entry.file_name();
        if is_temp_name(&name) {
            continue;
        }
        match refresh_path(&entry.path(), true, fuse_supported) {
            Ok(true) => refreshed += 1,
            Ok(false) => {}
            Err(error) => a.log(&format!("FUSE 启动刷新失败：{error}")),
        }
    }
    if refreshed > 0 {
        a.log(&format!("FUSE 根目录启动刷新：{refreshed} 个文件"));
    }
}
