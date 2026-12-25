use crate::{fuse_refresh, App, Result};
use std::collections::{BTreeSet, HashMap};
use std::ffi::{CString, OsStr};
use std::fs;
use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

const LOWER_ROOT: &str = "/data/media/0";
const FUSE_ROOT: &str = "/storage/emulated/0";
const WATCH_MASK: u32 = libc::IN_CLOSE_WRITE
    | libc::IN_MOVED_TO
    | libc::IN_DELETE
    | libc::IN_MOVED_FROM
    | libc::IN_CREATE
    | libc::IN_MOVE_SELF
    | libc::IN_DELETE_SELF;
const QUIET_WINDOW: Duration = Duration::from_millis(800);
const AM_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Clone, Eq, Ord, PartialEq, PartialOrd)]
enum Target {
    File(PathBuf),
    Dir(PathBuf),
}

pub struct Handle {
    stop_fd: Arc<OwnedFd>,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Handle {
    pub fn stop(&mut self) {
        if !self.stop.load(Ordering::Relaxed) {
            self.stop.store(true, Ordering::Relaxed);
            let one = 1u64;
            unsafe {
                libc::write(self.stop_fd.as_raw_fd(), (&one as *const u64).cast(), 8);
            }
        }
    }

    pub fn is_finished(&self) -> bool {
        self.thread.as_ref().is_none_or(|thread| thread.is_finished())
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        self.stop();
    }
}

pub fn spawn(app: App) -> Option<Handle> {
    let fallback = app.clone();
    let raw = unsafe { libc::eventfd(0, libc::EFD_CLOEXEC | libc::EFD_NONBLOCK) };
    if raw < 0 {
        fallback.log(&format!(
            "媒体扫描停止事件创建失败：{}",
            io::Error::last_os_error()
        ));
        return None;
    }
    let stop_fd = Arc::new(unsafe { OwnedFd::from_raw_fd(raw) });
    let stop = Arc::new(AtomicBool::new(false));
    let stop_thread = stop.clone();
    let stop_fd_thread = stop_fd.clone();
    let thread = match std::thread::Builder::new()
        .name("media-scan".into())
        .spawn(move || {
            let result = run(&app, &stop_fd_thread, &stop_thread);
            if let Err(error) = result {
                app.log(&format!("媒体扫描监听器失败：{error}"));
            }
        }) {
        Ok(thread) => Some(Handle {
            stop_fd,
            stop,
            thread: Some(thread),
        }),
        Err(error) => {
            fallback.log(&format!("媒体扫描线程启动失败：{error}"));
            None
        }
    };
    thread
}

fn run(app: &App, stop_fd: &OwnedFd, stop: &AtomicBool) -> Result<()> {
    let raw = unsafe { libc::inotify_init1(libc::IN_CLOEXEC | libc::IN_NONBLOCK) };
    if raw < 0 {
        return Err(io::Error::last_os_error().into());
    }
    let fd = unsafe { OwnedFd::from_raw_fd(raw) };
    let fuse_supported = fuse_refresh::supported();
    let mut watches = HashMap::new();
    add_tree(fd.as_raw_fd(), Path::new(LOWER_ROOT), &mut watches)?;
    fuse_refresh::refresh_existing_root(app, fuse_supported);

    let mut pending = BTreeSet::new();
    let mut deadline: Option<Instant> = None;
    enqueue_existing_root_media(&mut pending, &mut deadline);
    let mut buf = [0u8; 16384];
    loop {
        let now = Instant::now();
        let timeout = deadline
            .map(|deadline| {
                deadline
                    .saturating_duration_since(now)
                    .as_millis()
                    .min(i32::MAX as u128)
                    .max(0) as i32
            })
            .unwrap_or(-1);
        if stop.load(Ordering::Relaxed) {
            break;
        }
        let mut pfd = [
            libc::pollfd {
                fd: fd.as_raw_fd(),
                events: libc::POLLIN,
                revents: 0,
            },
            libc::pollfd {
                fd: stop_fd.as_raw_fd(),
                events: libc::POLLIN,
                revents: 0,
            },
        ];
        let ready = unsafe { libc::poll(pfd.as_mut_ptr(), 2, timeout) };
        if ready < 0 {
            let error = io::Error::last_os_error();
            if error.kind() == io::ErrorKind::Interrupted {
                continue;
            }
            return Err(error.into());
        }
        if ready > 0 && pfd[1].revents & libc::POLLIN != 0 {
            break;
        }
        if ready > 0 && pfd[0].revents & libc::POLLIN != 0 {
            read_events(
                app,
                fd.as_raw_fd(),
                fuse_supported,
                &mut watches,
                &mut pending,
                &mut deadline,
                &mut buf,
            )?;
        }
        if deadline.is_some_and(|deadline| Instant::now() >= deadline) {
            flush(app, &mut pending, stop);
            deadline = None;
        }
    }
    Ok(())
}

fn read_events(
    app: &App,
    fd: RawFd,
    fuse_supported: bool,
    watches: &mut HashMap<i32, PathBuf>,
    pending: &mut BTreeSet<Target>,
    deadline: &mut Option<Instant>,
    buf: &mut [u8; 16384],
) -> io::Result<()> {
    let header = std::mem::size_of::<libc::inotify_event>();
    loop {
        let n = unsafe { libc::read(fd, buf.as_mut_ptr().cast(), buf.len()) };
        if n == 0 {
            break;
        }
        if n < 0 {
            let error = io::Error::last_os_error();
            if error.kind() == io::ErrorKind::WouldBlock {
                break;
            }
            return Err(error);
        }
        let n = n as usize;
        let mut offset = 0usize;
        while offset + header <= n {
            let event = unsafe {
                (buf.as_ptr().add(offset) as *const libc::inotify_event).read_unaligned()
            };
            let name_len = event.len as usize;
            if offset + header + name_len > n {
                break;
            }
            if event.mask & libc::IN_IGNORED != 0
                || event.mask & (libc::IN_DELETE_SELF | libc::IN_MOVE_SELF) != 0
            {
                watches.remove(&event.wd);
                offset += header + name_len;
                continue;
            }
            let Some(dir) = watches.get(&event.wd).cloned() else {
                offset += header + name_len;
                continue;
            };
            let raw = &buf[offset + header..offset + header + name_len];
            let raw = raw.split(|byte| *byte == 0).next().unwrap_or(&[]);
            let name = OsStr::from_bytes(raw);
            if fuse_refresh::is_temp_name(name) {
                offset += header + name_len;
                continue;
            }
            let full = dir.join(name);
            if event.mask & libc::IN_ISDIR != 0 {
                if event.mask & (libc::IN_CREATE | libc::IN_MOVED_TO) != 0
                    && !skip_tree(&full)
                {
                    let _ = add_tree(fd, &full, watches);
                    if let Some(target) = directory_target(&full) {
                        enqueue(target, pending, deadline);
                    }
                }
                offset += header + name_len;
                continue;
            }
            if event.mask & (libc::IN_DELETE | libc::IN_MOVED_FROM) != 0 {
                match fuse_refresh::clear_deleted_path(&full, fuse_supported) {
                    Ok(true) => {}
                    Ok(false) => {}
                    Err(error) => {
                        app.log(&format!("FUSE 删除刷新失败 {}：{error}", full.display()))
                    }
                }
                if is_media(name) {
                    let target = if dir == Path::new(LOWER_ROOT) {
                        file_target(&full)
                    } else {
                        directory_target(&dir)
                    };
                    if let Some(target) = target {
                        enqueue(target, pending, deadline);
                    }
                }
                offset += header + name_len;
                continue;
            }
            if event.mask & (libc::IN_CLOSE_WRITE | libc::IN_MOVED_TO) != 0 {
                if let Err(error) = fuse_refresh::refresh_path(&full, true, fuse_supported) {
                    app.log(&format!("FUSE 刷新失败 {}：{error}", full.display()));
                }
            }
            if event.mask & (libc::IN_CLOSE_WRITE | libc::IN_MOVED_TO) != 0
                && is_media(name)
            {
                let target = if dir == Path::new(LOWER_ROOT) {
                    file_target(&full)
                } else {
                    directory_target(&dir)
                };
                if let Some(target) = target {
                    enqueue(target, pending, deadline);
                }
            }
            offset += header + name_len;
        }
    }
    Ok(())
}

fn add_tree(fd: RawFd, root: &Path, watches: &mut HashMap<i32, PathBuf>) -> Result<()> {
    if skip_tree(root) {
        return Ok(());
    }
    let c = CString::new(root.as_os_str().as_bytes())
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))?;
    let wd = unsafe { libc::inotify_add_watch(fd, c.as_ptr(), WATCH_MASK | libc::IN_ONLYDIR) };
    if wd < 0 {
        return Err(io::Error::last_os_error().into());
    }
    watches.insert(wd, root.to_path_buf());
    let entries = match fs::read_dir(root) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::PermissionDenied => return Ok(()),
        Err(error) => return Err(error.into()),
    };
    for entry in entries.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_dir() {
            let _ = add_tree(fd, &entry.path(), watches);
        }
    }
    Ok(())
}

fn skip_tree(path: &Path) -> bool {
    let Ok(relative) = path.strip_prefix(LOWER_ROOT) else {
        return true;
    };
    relative.components().any(|component| {
        let name = component.as_os_str().as_bytes();
        name == b"Android" || name.starts_with(b".")
    })
}

fn file_target(lower: &Path) -> Option<Target> {
    let relative = lower.strip_prefix(LOWER_ROOT).ok()?;
    Some(Target::File(Path::new(FUSE_ROOT).join(relative)))
}

fn directory_target(lower: &Path) -> Option<Target> {
    let relative = lower.strip_prefix(LOWER_ROOT).ok()?;
    let fuse = Path::new(FUSE_ROOT).join(relative);
    if fuse == Path::new(FUSE_ROOT) {
        None
    } else {
        Some(Target::Dir(fuse))
    }
}

fn enqueue(target: Target, pending: &mut BTreeSet<Target>, deadline: &mut Option<Instant>) {
    pending.insert(target);
    *deadline = Some(Instant::now() + QUIET_WINDOW);
}

fn enqueue_existing_root_media(
    pending: &mut BTreeSet<Target>,
    deadline: &mut Option<Instant>,
) {
    let Ok(entries) = fs::read_dir(LOWER_ROOT) else {
        return;
    };
    for entry in entries.flatten() {
        if entry.file_type().is_ok_and(|kind| kind.is_file()) && is_media(&entry.file_name()) {
            if let Some(target) = file_target(&entry.path()) {
                enqueue(target, pending, deadline);
            }
        }
    }
}

fn flush(app: &App, pending: &mut BTreeSet<Target>, stop: &AtomicBool) {
    for target in std::mem::take(pending) {
        if stop.load(Ordering::Relaxed) {
            return;
        }
        let path = match target {
            Target::File(path) | Target::Dir(path) => path,
        };
        let uri = file_uri(&path);
        let mut child = match Command::new("/system/bin/am")
            .args([
                "broadcast",
                "-a",
                "android.intent.action.MEDIA_SCANNER_SCAN_FILE",
                "-d",
                &uri,
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            Ok(child) => child,
            Err(error) => {
                app.log(&format!("媒体扫描失败({error}): {}", path.display()));
                continue;
            }
        };
        let deadline = Instant::now() + AM_TIMEOUT;
        let result: std::result::Result<(), String> = loop {
            match child.try_wait() {
                Ok(Some(status)) if status.success() => break Ok(()),
                Ok(Some(status)) => break Err(status.to_string()),
                Ok(None) if Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(50));
                }
                Ok(None) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    break Err(format!("超时({}s)", AM_TIMEOUT.as_secs()));
                }
                Err(error) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    break Err(error.to_string());
                }
            }
        };
        if let Err(error) = result {
            app.log(&format!("媒体扫描失败({error}): {}", path.display()));
        }
    }
}

fn file_uri(path: &Path) -> String {
    let mut uri = String::from("file://");
    for byte in path.as_os_str().as_bytes() {
        if byte.is_ascii_alphanumeric() || matches!(*byte, b'-' | b'.' | b'_' | b'~' | b'/') {
            uri.push(*byte as char);
        } else {
            uri.push_str(&format!("%{byte:02X}"));
        }
    }
    uri
}

fn is_media(name: &OsStr) -> bool {
    let Some(extension) = Path::new(name).extension().and_then(OsStr::to_str) else {
        return false;
    };
    matches!(
        extension.to_ascii_lowercase().as_str(),
        "mp3"
            | "flac"
            | "wav"
            | "ogg"
            | "oga"
            | "opus"
            | "m4a"
            | "aac"
            | "wma"
            | "amr"
            | "mid"
            | "midi"
            | "mka"
            | "mp4"
            | "m4v"
            | "mkv"
            | "avi"
            | "mov"
            | "wmv"
            | "webm"
            | "3gp"
            | "3g2"
            | "flv"
            | "ts"
            | "m2ts"
            | "jpg"
            | "jpeg"
            | "png"
            | "gif"
            | "webp"
            | "heic"
            | "heif"
            | "bmp"
            | "tif"
            | "tiff"
            | "dng"
            | "raw"
            | "pdf"
    )
}
