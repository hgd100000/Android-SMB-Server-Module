use crate::{config, Result};
use std::{
    fs,
    io::Write,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};
const MAX_LOG_FILE_BYTES: u64 = 1_048_576;
pub fn boot_id() -> Result<String> {
    let id = fs::read_to_string("/proc/sys/kernel/random/boot_id")?
        .trim()
        .to_string();
    if id.is_empty() || !id.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-') {
        return Err("内核 boot_id 无效".into());
    }
    Ok(id)
}
pub fn changed(rt: &Path, boot: &str) -> bool {
    fs::read_to_string(rt.join("log/.boot-id"))
        .map(|s| s.trim() != boot)
        .unwrap_or(true)
}
fn check_dir(path: &Path) -> Result<()> {
    if let Ok(meta) = fs::symlink_metadata(path) {
        if meta.is_symlink() || !meta.is_dir() {
            return Err(format!("日志目录必须是真实目录：{}", path.display()).into());
        }
    }
    Ok(())
}
// Caller holds control.lock and stops module writers before a boot transition.
// Logs are kept only for the current boot; a reboot removes the old log and
// diagnostic files instead of keeping a growing history.
pub fn prepare(rt: &Path, boot: &str) -> Result<bool> {
    use std::os::unix::fs::PermissionsExt;
    if !changed(rt, boot) {
        return Ok(false);
    }
    let log = rt.join("log");
    let history = rt.join("log-history");
    check_dir(&log)?;
    check_dir(&history)?;
    if log.exists() {
        fs::remove_dir_all(&log)?;
    }
    if history.exists() {
        fs::remove_dir_all(&history)?;
    }
    let stamp = rt.join("auto_diagnostic.stamp");
    if let Ok(meta) = fs::symlink_metadata(&stamp) {
        if meta.is_dir() {
            let _ = fs::remove_dir_all(&stamp);
        } else {
            let _ = fs::remove_file(&stamp);
        }
    }
    fs::create_dir_all(&log)?;
    fs::set_permissions(&log, fs::Permissions::from_mode(0o700))?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let mut f = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log.join("module.log"))?;
    writeln!(
        f,
        "{now} component=smbctl BOOT_LOG_BEGIN boot_id={boot} (old logs cleared)"
    )?;
    f.sync_all()?;
    config::atomic(&log.join(".boot-id"), format!("{boot}\n").as_bytes(), 0o600)?;
    Ok(true)
}

/// Keep raw child/process logs bounded as well. The module logger has its own
/// rotation; this caps Samba stdout/stderr, wsdd2, diagnosis files and the
/// previous module log so a failure storm cannot fill the data partition.
pub fn cap_runtime(rt: &Path) {
    let Ok(entries) = fs::read_dir(rt.join("log")) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        if name == "module.log" || name == ".boot-id" {
            continue;
        }
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if !meta.is_file() || meta.len() <= MAX_LOG_FILE_BYTES {
            continue;
        }
        if let Ok(file) = fs::OpenOptions::new().write(true).open(&path) {
            let _ = file.set_len(0);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};
    fn dir(name: &str) -> PathBuf {
        let p = PathBuf::from(format!(
            "/data/local/tmp/smb-log-test-{}-{name}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(p.join("log")).unwrap();
        p
    }
    #[test]
    fn reboot_clears_current_logs_and_history() {
        let p = dir("clear");
        fs::write(p.join("log/notify_stderr.log"), "old failure").unwrap();
        fs::write(p.join("auto_diagnostic.stamp"), "old").unwrap();
        fs::create_dir_all(p.join("log-history/boot-old")).unwrap();
        fs::write(p.join("log-history/boot-old/module.log"), "history").unwrap();
        assert!(prepare(&p, "a").unwrap());
        assert!(!p.join("log/notify_stderr.log").exists());
        assert!(!p.join("log-history").exists());
        assert!(!p.join("auto_diagnostic.stamp").exists());
        assert!(fs::read_to_string(p.join("log/module.log"))
            .unwrap()
            .contains("old logs cleared"));
        fs::write(p.join("log/current.log"), "current").unwrap();
        assert!(!prepare(&p, "a").unwrap());
        assert!(p.join("log/current.log").exists());
        assert!(prepare(&p, "b").unwrap());
        assert!(!p.join("log/current.log").exists());
        fs::remove_dir_all(p).unwrap();
    }
    #[test]
    fn symlink_log_dir_is_rejected() {
        let p = dir("symlink");
        let outside = p.join("outside");
        fs::create_dir_all(&outside).unwrap();
        fs::write(outside.join("keep"), "keep").unwrap();
        fs::remove_dir_all(p.join("log")).unwrap();
        std::os::unix::fs::symlink(&outside, p.join("log")).unwrap();
        assert!(prepare(&p, "a").is_err());
        assert_eq!(fs::read_to_string(outside.join("keep")).unwrap(), "keep");
        fs::remove_dir_all(p).unwrap();
    }
    #[test]
    fn runtime_logs_are_capped_without_touching_current_module_log() {
        let p = dir("cap");
        fs::write(
            p.join("log/smbd.stderr.log"),
            vec![b'x'; (MAX_LOG_FILE_BYTES + 1) as usize],
        )
        .unwrap();
        fs::write(p.join("log/module.log"), "current").unwrap();
        fs::write(p.join("log/module.log.1"), "old").unwrap();
        cap_runtime(&p);
        assert_eq!(fs::metadata(p.join("log/smbd.stderr.log")).unwrap().len(), 0);
        assert_eq!(fs::read_to_string(p.join("log/module.log")).unwrap(), "current");
        assert_eq!(fs::read_to_string(p.join("log/module.log.1")).unwrap(), "old");
        fs::remove_dir_all(p).unwrap();
    }
}
