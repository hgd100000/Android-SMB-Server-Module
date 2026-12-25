use crate::{config, fuse_refresh, logs, media_scan, os, storage, App, Result};
use std::{
    collections::VecDeque,
    fs,
    os::fd::AsRawFd,
    os::unix::process::CommandExt,
    path::PathBuf,
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

static STOP: AtomicBool = AtomicBool::new(false);
extern "C" fn signal(_: i32) {
    STOP.store(true, Ordering::Relaxed);
}

struct PidFile(PathBuf);
impl Drop for PidFile {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn watchers(a: &App) -> Result<Vec<os::Process>> {
    let exe = a.bin("smbctl");
    Ok(os::processes(&[exe])?
        .into_iter()
        .filter(|process| {
            fs::read(format!("/proc/{}/cmdline", process.pid))
                .map(|bytes| bytes.split(|b| *b == 0).any(|arg| arg == b"watch"))
                .unwrap_or(false)
        })
        .collect())
}

pub fn stop(a: &App) -> Result<()> {
    let current = std::process::id() as i32;
    let ps: Vec<_> = watchers(a)?
        .into_iter()
        .filter(|process| process.pid != current)
        .collect();
    os::terminate(&ps)?;
    let _ = fs::remove_file(a.rt.join("watch.pid"));
    Ok(())
}

/// Replace any existing watcher. Deterministic replacement avoids a race with
/// a listener that has just stopped for a network loss and is exiting.
pub fn ensure(a: &App) -> Result<()> {
    stop(a)?;
    let mut command = Command::new(std::env::current_exe()?);
    command
        .arg("watch")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    os::setsid(&mut command);
    let child = command.spawn()?;
    let pid = child.id() as i32;
    if os::detach_pid(pid).is_empty() {
        a.log(&format!("cgroup 迁移失败：watcher pid={pid}"));
    }
    Ok(())
}

fn applied_config_matches(applied_raw: &str, current: &config::Config) -> bool {
    let mut applied: config::Config = serde_json::from_str(applied_raw).unwrap_or_default();
    let mut current = current.clone();
    applied.remove("NOTIFY_ENABLED");
    current.remove("NOTIFY_ENABLED");
    applied.remove("AUTO_START");
    current.remove("AUTO_START");
    applied.remove("AUTO_RECONNECT");
    current.remove("AUTO_RECONNECT");
    applied == current
}

fn note_waiting_network(a: &App, c: &config::Config) {
    let marker = a.rt.join("waiting_network");
    if !marker.exists() {
        let _ = config::atomic(&marker, b"1", 0o600);
        a.notify_waiting(c);
    }
}

/// Returns false when the service is disabled and this watcher should exit.
pub fn reconcile(a: &App) -> Result<bool> {
    let _lock = a.lock()?;
    let mut c = a.load()?;
    let n = os::network()?;
    if c["ENABLED"] != "1" {
        let was_running = !a.pids()?.is_empty();
        if was_running {
            a.halt()?;
            a.notify_state(&c, false);
        }
        a.clear_boot_wait();
        a.clear_network_wait();
        a.card()?;
        return Ok(false);
    }
    let running = !a.pids()?.is_empty();
    if c["AUTO_RECONNECT"] == "0"
        && a.auto_reconnect_wait_marker().exists()
        && !a.boot_waiting()
    {
        a.stop(&mut c)?;
        a.card()?;
        a.log("自动恢复已关闭，结束网络等待");
        return Ok(false);
    }
    let pending_auth = a.rt.join("pending_auth_start").exists()
        && c["AUTH_MODE"] == "user"
        && !a.password();
    let shares_ready = a.shares_ready(&c)?;
    if n.is_empty() {
        if c["AUTO_RECONNECT"] == "1"
            && !a.boot_waiting()
            && (running || (shares_ready && !pending_auth))
        {
            let _ = config::atomic(&a.auto_reconnect_wait_marker(), b"1", 0o600);
        }
        if !running {
            note_waiting_network(a, &c);
        }
    } else {
        a.clear_network_wait();
    }
    if pending_auth {
        return Ok(true);
    }
    if !shares_ready {
        let was_running = !a.pids()?.is_empty();
        if was_running {
            a.halt()?;
            a.notify_state(&c, false);
        }
        a.card()?;
        return Ok(true);
    }
    if n.is_empty() {
        // The main loop owns the one-shot disconnect debounce and exit path.
        return Ok(true);
    }
    let key = os::key(&n);
    let old = fs::read_to_string(a.rt.join("interface_key")).unwrap_or_default();
    let applied = fs::read_to_string(a.rt.join("applied_config.json")).unwrap_or_default();
    if old != key
        || !applied_config_matches(&applied, &c)
        || !a.ready(&c)?
    {
        a.halt()?;
        a.start(&mut c)?;
    }
    a.ensure_wsd(&c);
    a.ensure_netbios(&c);
    if a.boot_waiting() && a.ready(&c)? {
        a.finish_boot_wait();
    }
    a.card()?;
    Ok(true)
}

fn stop_for_network_loss(a: &App) -> Result<bool> {
    let _lock = a.lock()?;
    let mut c = a.load()?;
    if c["ENABLED"] != "1" {
        return Ok(true);
    }
    if !os::network()?.is_empty() {
        return Ok(false);
    }
    a.stop(&mut c)?;
    a.card()?;
    a.log("断网清场完成：SMB 已停止，监听器退出");
    Ok(true)
}

fn suspend_for_network_loss(a: &App) -> Result<()> {
    let _lock = a.lock()?;
    let c = a.load()?;
    if c["ENABLED"] != "1" || c["AUTO_RECONNECT"] != "1" {
        return Ok(());
    }
    if !os::network()?.is_empty() || a.pids()?.is_empty() {
        return Ok(());
    }
    a.halt()?;
    let _ = config::atomic(&a.auto_reconnect_wait_marker(), b"1", 0o600);
    note_waiting_network(a, &c);
    a.card()?;
    a.log("断网暂停：SMB 相关进程已停止，等待可信网络");
    Ok(())
}

struct LoopSnapshot {
    config: Result<config::Config>,
    network: Result<Vec<(String, String)>>,
    shares_ready: Option<bool>,
}

impl LoopSnapshot {
    fn capture(a: &App) -> Self {
        let config = a.load();
        let network = os::network();
        let shares_ready = config.as_ref().ok().and_then(|c| a.shares_ready(c).ok());
        Self {
            config,
            network,
            shares_ready,
        }
    }

    fn signature(&self) -> Option<String> {
        let c = self.config.as_ref().ok()?;
        let n = self.network.as_ref().ok()?;
        let ready = self.shares_ready?;
        Some(format!(
            "{}\n{}\n{ready}",
            serde_json::to_string(c).ok()?,
            os::key(n)
        ))
    }
}

fn update_aux(a: &App, media: &mut Option<media_scan::Handle>) {
    let running = a.pids().map(|p| !p.is_empty()).unwrap_or(false);
    if running {
        if media
            .as_ref()
            .is_some_and(|handle| handle.is_finished())
        {
            *media = None;
        }
        if media.is_none() {
            *media = media_scan::spawn(a.clone());
        }
    } else if let Some(mut handle) = media.take() {
        handle.stop();
    }
}

pub fn run(a: &App) -> Result<()> {
    let _singleton = match os::Lock::new(&a.rt.join("watch.lock"), true) {
        Ok(lock) => lock,
        Err(e) => {
            if e.downcast_ref::<std::io::Error>()
                .and_then(|e| e.raw_os_error())
                == Some(libc::EWOULDBLOCK)
            {
                return Ok(());
            }
            return Err(e);
        }
    };
    if os::detach_self().is_empty() {
        a.log("cgroup 迁移失败：watcher");
    }
    {
        let _lock = a.lock()?;
        a.prepare_logs()?;
    }
    // Keep termination signals on the main thread: CE waiter threads inherit the
    // blocked mask below and can never swallow a stop request.
    let mut signal_mask: libc::sigset_t = unsafe { std::mem::zeroed() };
    unsafe {
        libc::sigemptyset(&mut signal_mask);
        libc::sigaddset(&mut signal_mask, libc::SIGTERM);
        libc::sigaddset(&mut signal_mask, libc::SIGINT);
        libc::pthread_sigmask(libc::SIG_BLOCK, &signal_mask, std::ptr::null_mut());
        let mut act: libc::sigaction = std::mem::zeroed();
        act.sa_sigaction = signal as *const () as usize;
        libc::sigemptyset(&mut act.sa_mask);
        libc::sigaction(libc::SIGTERM, &act, std::ptr::null_mut());
        libc::sigaction(libc::SIGINT, &act, std::ptr::null_mut());
    }
    let initial_config = a.load()?;
    let mut ce = if a.shares_ready(&initial_config)? {
        None
    } else {
        Some(storage::Events::new(&a.share_paths(&initial_config)?)?)
    };
    let net = os::netlink()?;
    let changes = os::inotify(&[&a.data])?;
    unsafe {
        libc::pthread_sigmask(libc::SIG_UNBLOCK, &signal_mask, std::ptr::null_mut());
    }
    let pid_path = a.rt.join("watch.pid");
    config::atomic(
        &pid_path,
        std::process::id().to_string().as_bytes(),
        0o600,
    )?;
    let _pid_file = PidFile(pid_path);
    a.log("WATCH 启动：rtnetlink + inotify + pidfd + CE 属性事件；事件驱动");
    if fuse_refresh::supported() {
        a.log("FUSE 修复：启用");
    } else {
        a.log("FUSE 修复：跳过（当前挂载不是 FUSE）");
    }
    let mut media: Option<media_scan::Handle> = None;

    let mut signature = String::new();
    let mut failures = 0u32;
    let mut retry: Option<Instant> = None;
    let mut children = Vec::new();
    let mut force = true;
    let mut crashes = VecDeque::new();
    let mut loss_deadline: Option<Instant> = None;
    let mut network_loss_handled = false;
    let mut log_cap_deadline = Instant::now() + Duration::from_secs(30);

    while !STOP.load(Ordering::Relaxed) {
        if Instant::now() >= log_cap_deadline {
            logs::cap_runtime(&a.rt);
            log_cap_deadline = Instant::now() + Duration::from_secs(30);
        }
        let mut snap = LoopSnapshot::capture(a);
        if let Ok(c) = snap.config.as_ref() {
            if let Ok(paths) = a.share_paths(c) {
                if ce
                    .as_ref()
                    .is_some_and(|events| !events.matches(&paths))
                {
                    // A blocking Bionic property wait is not a cancellable fd.
                    // Re-exec this watcher on a user-scope change, disposing its
                    // old thread atomically; server processes remain untouched.
                    a.log("WATCH 存储用户范围变化，重新加载事件监听器");
                    return Err(Command::new(std::env::current_exe()?)
                        .arg("watch")
                        .exec()
                        .into());
                }
            }
            if ce.is_some() && snap.shares_ready.unwrap_or(false) {
                // Bionic property waiters cannot be cancelled. Re-exec once
                // storage is ready, dropping the CE threads before a network
                // outage can put the watcher into low-power waiting.
                a.log("WATCH 存储已就绪，重新加载事件监听器");
                return Err(Command::new(std::env::current_exe()?)
                    .arg("watch")
                    .exec()
                    .into());
            }
        }
        let mut reconciled = false;
        match (&snap.config, &snap.network, snap.signature()) {
            (_, _, Some(now)) => {
                let changed = now != signature;
                if changed {
                    failures = 0;
                    retry = None;
                }
                if changed || force || retry.is_some_and(|t| t <= Instant::now()) {
                    match reconcile(a) {
                        Ok(true) => {
                            failures = 0;
                            retry = None;
                        }
                        Ok(false) => {
                            break;
                        }
                        Err(e) => {
                            a.log(&format!("WATCH 状态协调失败：{e}"));
                            failures += 1;
                            retry = if failures <= 3 {
                                Some(Instant::now() + Duration::from_secs(1 << failures))
                            } else {
                                None
                            };
                        }
                    }
                    signature = now;
                    children = a.pids()?;
                    force = false;
                    reconciled = true;
                }
            }
            (Err(e), _, _) => {
                a.log(&format!("WATCH 配置无效：{e}"));
                retry = None;
                force = false;
            }
            (_, Err(e), _) => {
                a.log(&format!("WATCH 读取网络状态失败：{e}"));
                retry = None;
                force = false;
            }
            _ => {
                a.log("WATCH 配置无效：共享目录状态不可用");
                retry = None;
                force = false;
            }
        }
        if reconciled {
            snap = LoopSnapshot::capture(a);
        }
        if ce.is_none() {
            if let Ok(c) = snap.config.as_ref() {
                if !snap.shares_ready.unwrap_or(true) {
                    if let Ok(paths) = a.share_paths(c) {
                        ce = storage::Events::new(&paths).ok();
                    }
                }
            }
        }
        update_aux(a, &mut media);
        if STOP.load(Ordering::Relaxed) {
            break;
        }

        let network_gone = match snap.network.as_ref() {
            Ok(n) => n.is_empty(),
            Err(_) => true,
        };
        if network_gone && !a.boot_waiting() {
            if !network_loss_handled {
                let deadline =
                    *loss_deadline.get_or_insert_with(|| Instant::now() + Duration::from_secs(3));
                if Instant::now() >= deadline {
                    let running = !a.pids()?.is_empty();
                    let auto_reconnect = snap
                        .config
                        .as_ref()
                        .is_ok_and(|c| c["AUTO_RECONNECT"] == "1");
                    if running {
                        if auto_reconnect {
                            match suspend_for_network_loss(a) {
                                Ok(()) => {
                                    network_loss_handled = true;
                                    loss_deadline = None;
                                    children.clear();
                                    crashes.clear();
                                }
                                Err(e) => {
                                    a.log(&format!("WATCH 断网暂停失败：{e}"));
                                    loss_deadline =
                                        Some(Instant::now() + Duration::from_secs(1));
                                }
                            }
                        } else {
                            match stop_for_network_loss(a) {
                                Ok(true) => break,
                                Ok(false) => {
                                    loss_deadline = None;
                                    force = true;
                                    continue;
                                }
                                Err(e) => {
                                    a.log(&format!("WATCH 断网清场失败：{e}"));
                                    loss_deadline =
                                        Some(Instant::now() + Duration::from_secs(1));
                                }
                            }
                        }
                    } else {
                        network_loss_handled = true;
                        loss_deadline = None;
                    }
                }
            }
        } else {
            loss_deadline = None;
            network_loss_handled = false;
        }
        update_aux(a, &mut media);

        let mut p = vec![
            libc::pollfd {
                fd: net.as_raw_fd(),
                events: libc::POLLIN,
                revents: 0,
            },
            libc::pollfd {
                fd: changes.as_raw_fd(),
                events: libc::POLLIN,
                revents: 0,
            },
            libc::pollfd {
                fd: ce
                    .as_ref()
                    .map(|events| events.fd.as_raw_fd())
                    .unwrap_or(-1),
                events: libc::POLLIN,
                revents: 0,
            },
        ];
        let storage_dirs = snap.config.as_ref().ok().and_then(|c| {
            if snap.shares_ready.unwrap_or(false) {
                None
            } else {
                let paths = a.share_paths(c).ok()?;
                storage::directory_events(&paths)
            }
        });
        p.push(libc::pollfd {
            fd: storage_dirs.as_ref().map(|f| f.as_raw_fd()).unwrap_or(-1),
            events: libc::POLLIN,
            revents: 0,
        });
        // Recheck after arming directory events to close the create/watch race.
        if storage_dirs.is_some()
            && snap
                .config
                .as_ref()
                .is_ok_and(|c| a.shares_ready(c).unwrap_or(false))
        {
            force = true;
            continue;
        }
        let master = children
            .iter()
            .min_by_key(|p| (p.start.parse::<u64>().unwrap_or(u64::MAX), p.pid));
        p.push(libc::pollfd {
            fd: master
                .map(|p| p.handle.as_raw_fd())
                .unwrap_or(-1),
            events: libc::POLLIN,
            revents: 0,
        });
        let wsd_children = a.wsd_pids()?;
        p.push(libc::pollfd {
            fd: wsd_children
                .first()
                .map(|p| p.handle.as_raw_fd())
                .unwrap_or(-1),
            events: libc::POLLIN,
            revents: 0,
        });
        let wsd_lock_children = a.wsd_lock_pids()?;
        p.push(libc::pollfd {
            fd: wsd_lock_children
                .first()
                .map(|p| p.handle.as_raw_fd())
                .unwrap_or(-1),
            events: libc::POLLIN,
            revents: 0,
        });
        let remaining = |deadline: Instant| -> i32 {
            deadline
                .saturating_duration_since(Instant::now())
                .as_millis()
                .min(i32::MAX as u128)
                .max(1) as i32
        };
        let timeout = [
            retry.map(remaining),
            loss_deadline.map(remaining),
            Some(remaining(log_cap_deadline)),
        ]
            .into_iter()
            .flatten()
            .min()
            .unwrap_or(-1);
        if STOP.load(Ordering::Relaxed) {
            break;
        }
        os::poll(&mut p, timeout)?;
        if STOP.load(Ordering::Relaxed) {
            break;
        }
        if p[2].revents != 0 {
            if let Some(events) = ce.as_ref() {
                events.drain();
            }
            force = true;
        }
        if p[3].revents != 0 {
            force = true;
        }
        if p.get(4).is_some_and(|p| p.revents != 0) {
            children.clear();
            let now = Instant::now();
            while crashes
                .front()
                .is_some_and(|t| now.duration_since(*t) >= Duration::from_secs(30))
            {
                crashes.pop_front();
            }
            crashes.push_back(now);
            if crashes.len() > 3 {
                retry = Some(now + Duration::from_secs(30));
                force = false;
                a.log("WATCH 连续崩溃：30 秒后重试");
            } else {
                force = true;
            }
        }
        if !wsd_children.is_empty() && p.get(5).is_some_and(|p| p.revents != 0) {
            a.log("WSD 已退出，等待协调重启");
            force = true;
        }
        if !wsd_lock_children.is_empty() && p.get(6).is_some_and(|p| p.revents != 0) {
            a.log("WSD 多播锁已退出，等待协调重启");
            force = true;
        }
        if p[0].revents != 0 || p[1].revents != 0 {
            // One bounded coalescing window per burst. It cannot be extended by event storms.
            let until = Instant::now() + Duration::from_millis(120);
            os::drain(&net);
            os::drain(&changes);
            while Instant::now() < until && !STOP.load(Ordering::Relaxed) {
                let mut q = [
                    libc::pollfd {
                        fd: net.as_raw_fd(),
                        events: libc::POLLIN,
                        revents: 0,
                    },
                    libc::pollfd {
                        fd: changes.as_raw_fd(),
                        events: libc::POLLIN,
                        revents: 0,
                    },
                ];
                os::poll(
                    &mut q,
                    until
                        .saturating_duration_since(Instant::now())
                        .as_millis()
                        .max(1) as i32,
                )?;
                os::drain(&net);
                os::drain(&changes);
            }
        }
    }
    a.log("WATCH 已停止");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applied_config_ignores_live_switches() {
        let applied = config::parse(
            "AUTO_START=1\nAUTO_RECONNECT=1\nNOTIFY_ENABLED=1\nPORT=445\n",
        )
        .unwrap();
        let mut current = config::parse(
            "AUTO_START=0\nAUTO_RECONNECT=0\nNOTIFY_ENABLED=0\nPORT=445\n",
        )
        .unwrap();
        assert!(applied_config_matches(
            &serde_json::to_string(&applied).unwrap(),
            &current
        ));
        current.insert("PORT".into(), "1445".into());
        assert!(!applied_config_matches(
            &serde_json::to_string(&applied).unwrap(),
            &current
        ));
    }
}
