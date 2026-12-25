#![recursion_limit = "256"]

mod config;
mod device_name;
mod discovery;
mod fuse_refresh;
mod logs;
mod media_scan;
mod os;
mod password;
mod smbconf;
mod status;
mod storage;
mod watch;
use config::Config;
use std::{
    fs,
    io::Write,
    os::fd::AsRawFd,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const DATA_ROOT: &str = "/data/adb/android-smb-server";
const WSD_LOCK_CLASS: &str = "com.smbserver.android.WsdMulticastLock";

#[derive(Clone)]
struct App {
    module: PathBuf,
    data: PathBuf,
    rt: PathBuf,
}
impl App {
    fn new() -> Result<Self> {
        let module = std::env::current_exe()?
            .parent()
            .ok_or("无法确定模块的 bin 目录")?
            .parent()
            .ok_or("无法确定模块目录")?
            .to_path_buf();
        let data = std::env::var_os("ANDROID_SMB_DATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(DATA_ROOT));
        let rt = data.join("runtime");
        for d in [
            "log", "tmp", "lock", "state", "cache", "private", "run", "ncalrpc",
        ] {
            fs::create_dir_all(rt.join(d))?;
        }
        use std::os::unix::fs::PermissionsExt;
        for p in [&data, &rt, &rt.join("private")] {
            fs::set_permissions(p, fs::Permissions::from_mode(0o700))?
        }
        Ok(Self { module, data, rt })
    }
    fn prepare_logs(&self) -> Result<()> {
        let boot = logs::boot_id()?;
        if logs::changed(&self.rt, &boot) {
            if !self.pids()?.is_empty() {
                self.halt()?;
            }
            logs::prepare(&self.rt, &boot)?;
        }
        Ok(())
    }
    fn cfg(&self) -> PathBuf {
        self.data.join("config.conf")
    }
    fn load(&self) -> Result<Config> {
        config::load(&self.cfg())
    }
    fn lock(&self) -> Result<os::Lock> {
        os::Lock::new(&self.rt.join("control.lock"), false)
    }
    fn bin(&self, n: &str) -> PathBuf {
        self.module.join("bin").join(n)
    }
    fn live_module_directory(&self) -> PathBuf {
        self.module
            .strip_prefix("/data/adb/modules_update")
            .map(|relative| Path::new("/data/adb/modules").join(relative))
            .unwrap_or_else(|_| self.module.clone())
    }
    fn pids(&self) -> Result<Vec<os::Process>> {
        os::processes(&[self.bin("smbd")])
    }
    fn boot_wait_marker(&self) -> PathBuf {
        self.rt.join("boot_wait")
    }
    fn boot_waiting(&self) -> bool {
        self.boot_wait_marker().exists()
    }
    fn clear_boot_wait(&self) {
        let _ = fs::remove_file(self.boot_wait_marker());
    }
    fn network_wait_marker(&self) -> PathBuf {
        self.rt.join("waiting_network")
    }
    fn auto_reconnect_wait_marker(&self) -> PathBuf {
        self.rt.join("auto_reconnect_wait")
    }
    fn clear_network_wait(&self) {
        let _ = fs::remove_file(self.network_wait_marker());
        let _ = fs::remove_file(self.auto_reconnect_wait_marker());
    }
    fn finish_boot_wait(&self) {
        if self.boot_waiting() {
            self.clear_boot_wait();
            self.log("开机等待结束：可信局域网和共享存储已就绪");
        }
    }
    fn password(&self) -> bool {
        fs::read_to_string(self.rt.join("private/smbpasswd"))
            .unwrap_or_default()
            .lines()
            .any(|s| s.starts_with("root:0:"))
    }
    fn log(&self, s: &str) {
        let p = self.rt.join("log/module.log");
        let rotated = if fs::metadata(&p).map(|m| m.len() > 1048576).unwrap_or(false) {
            fs::rename(&p, self.rt.join("log/module.log.1")).is_ok()
        } else {
            false
        };
        if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(p) {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();
            let _ = writeln!(
                f,
                "{now} component=smbctl pid={} {}",
                std::process::id(),
                s.replace(['\n', '\r'], " ")
            );
        }
        if rotated {
            logs::cap_runtime(&self.rt);
        }
    }
    fn notify_text(&self, c: &Config, text: &str) {
        if c["NOTIFY_ENABLED"] != "1" {
            return;
        }
        let dex = self.bin("smbnotify.dex");
        if !dex.is_file() {
            self.log("通知 Dex 缺失，跳过通知");
            return;
        }
        let payload = format!(
            "TYPE|state\nTITLE|SMB Server\nTEXT|{text}\nBIGTEXT|{text}\nEND\n"
        );
        let mut command = Command::new("/system/bin/app_process");
        command
            .arg("/system/bin")
            .arg("com.smbserver.android.SmbNotifyUtil")
            .args(["notify", "--stdin"])
            .env("CLASSPATH", &dex)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        os::setsid(&mut command);
        let mut child = match command.spawn() {
            Ok(child) => child,
            Err(e) => {
                self.log(&format!("通知发送失败：{e}"));
                return;
            }
        };
        let pid = child.id() as i32;
        if os::detach_pid(pid).is_empty() {
            self.log(&format!("cgroup 迁移失败：通知进程 pid={pid}"));
        }
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(payload.as_bytes());
        }
        let deadline = Instant::now() + Duration::from_secs(3);
        loop {
            match child.try_wait() {
                Ok(Some(status)) => {
                    if status.success() {
                        self.log(&format!("通知已发送：SMB Server {text}"));
                    } else {
                        self.log(&format!("通知发送失败：SMB Server {text}，{status}"));
                    }
                    break;
                }
                Ok(None) => {
                    if Instant::now() >= deadline {
                        let _ = child.kill();
                        let _ = child.wait();
                        self.log(&format!("通知发送超时，已回收：SMB Server {text}"));
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(20));
                }
                Err(e) => {
                    self.log(&format!("等待通知进程失败：{e}"));
                    let _ = child.kill();
                    let _ = child.wait();
                    break;
                }
            }
        }
    }
    fn notify_state(&self, c: &Config, running: bool) {
        self.notify_text(c, if running { "正在运行" } else { "已停止" });
    }
    fn notify_waiting(&self, c: &Config) {
        self.notify_text(c, "已暂停，等待可信网络");
    }
    fn effective_path(&self, s: &str) -> String {
        for prefix in ["/sdcard", "/storage/emulated/0"] {
            if s == prefix || s.starts_with(&format!("{prefix}/")) {
                let p = format!("/data/media/0{}", &s[prefix.len()..]);
                if Path::new(&p).is_dir() {
                    return p;
                }
            }
        }
        s.to_string()
    }
    fn share_paths(&self, c: &Config) -> Result<Vec<String>> {
        Ok(config::shares(c)?
            .into_iter()
            .filter(|share| share.enabled)
            .map(|share| share.path)
            .collect())
    }
    fn shares_ready(&self, c: &Config) -> Result<bool> {
        Ok(config::shares(c)?
            .iter()
            .filter(|share| share.enabled)
            .all(|share| storage::ready(&share.path)))
    }
    fn detach_current(&self) {
        if os::detach_self().is_empty() {
            self.log("cgroup 迁移失败：当前 smbctl 进程");
        }
    }
    fn detach_servers(&self) -> Result<()> {
        let names = [
            "smbd",
            "samba-dcerpcd",
            "rpcd_classic",
            "rpcd_lsad",
            "rpcd_winreg",
            "nmbd",
            "wsdd2",
        ];
        let ps = os::processes(&names.iter().map(|s| self.bin(s)).collect::<Vec<_>>())?;
        for process in &ps {
            if os::detach_pid(process.pid).is_empty() {
                self.log(&format!("cgroup 迁移失败：pid={}", process.pid));
            }
        }
        Ok(())
    }
    fn ready_with(&self, c: &Config, n: &[(String, String)], ps: &[os::Process]) -> bool {
        if ps.is_empty() {
            return false;
        }
        let socks = os::sockets(ps);
        let port = c["PORT"].parse().unwrap_or(445);
        if c["BIND_INTERFACES"] == "0" {
            return socks.contains(&("0.0.0.0".into(), port))
                || socks.contains(&("::".into(), port));
        }
        let interfaces = os::interfaces(c, n);
        interfaces.len() > 1
            && interfaces
                .iter()
                .all(|s| socks.contains(&(s.split('/').next().unwrap_or("").into(), port)))
    }
    fn ready(&self, c: &Config) -> Result<bool> {
        Ok(self.ready_with(c, &os::network()?, &self.pids()?))
    }
    fn halt(&self) -> Result<()> {
        let names = [
            "smbd",
            "samba-dcerpcd",
            "rpcd_classic",
            "rpcd_lsad",
            "rpcd_winreg",
            "nmbd",
            "wsdd2",
        ];
        let ps = os::processes(&names.iter().map(|s| self.bin(s)).collect::<Vec<_>>())?;
        os::terminate(&ps)?;
        let lock = self.wsd_lock_pids()?;
        if !lock.is_empty() {
            os::terminate(&lock)?;
        }
        self.clean_runtime_sockets();
        self.log("停机完成");
        Ok(())
    }
    fn clean_runtime_sockets(&self) {
        for relative in ["private/msg.sock", "ncalrpc/np"] {
            let dir = self.rt.join(relative);
            if let Ok(entries) = fs::read_dir(&dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    let _ = if path.is_dir() {
                        fs::remove_dir_all(&path)
                    } else {
                        fs::remove_file(&path)
                    };
                }
            }
        }
    }
    fn start(&self, c: &mut Config) -> Result<()> {
        if os::network()?.is_empty() {
            if c["AUTO_RECONNECT"] == "1" {
                self.halt()?;
                c.insert("ENABLED".into(), "1".into());
                config::save(&self.cfg(), c)?;
                self.card()?;
                return Ok(());
            }
            return Err("没有可绑定的可信任局域网".into());
        }
        self.clear_network_wait();
        self.prepare_logs()?;
        self.detach_current();
        use std::os::unix::fs::PermissionsExt;
        let mut required = vec![
            "smbd",
            "samba-dcerpcd",
            "rpcd_classic",
            "rpcd_lsad",
            "rpcd_winreg",
        ];
        if c["WSD_ENABLED"] == "1" {
            required.push("wsdd2");
        }
        if c["NETBIOS_ENABLED"] == "1" {
            required.push("nmbd");
        }
        for name in required {
            let m = fs::metadata(self.bin(name))?;
            if !m.is_file() || m.permissions().mode() & 0o111 == 0 {
                return Err(format!("服务组件缺少可执行权限：{name}").into());
            }
        }
        if !self.shares_ready(c)? {
            let was_running = self.pids().map(|p| !p.is_empty()).unwrap_or(false);
            self.halt()?;
            c.insert("ENABLED".into(), "1".into());
            config::save(&self.cfg(), c)?;
            if was_running {
                self.notify_state(c, false);
            }
            self.card()?;
            return Ok(());
        }
        if self.ready(c)? {
            self.ensure_wsd(c);
            self.ensure_netbios(c);
            self.finish_boot_wait();
            return Ok(());
        }
        self.halt()?;
        self.conf(c)?;
        let events = os::inotify(&[&self.rt.join("run"), &self.rt.join("log")])?;
        let stdout = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.rt.join("log/smbd.stdout.log"))?;
        let stderr = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.rt.join("log/smbd.stderr.log"))?;
        let mut command = Command::new(self.bin("smbd"));
        command
            .arg(format!("--log-basename={}", self.rt.join("log").display()))
            .args(["-D", "-s"])
            .arg(self.rt.join("smb.conf"))
            .env("ANDROID_SMB_LIBEXECDIR", self.module.join("bin"))
            .env("ANDROID_SMB_LOGFILEBASE", self.rt.join("log"))
            .env("TMPDIR", self.rt.join("tmp"))
            .stdout(stdout)
            .stderr(stderr);
        os::setsid(&mut command);
        let mut child = command.spawn()?;
        let child_pid = child.id() as i32;
        if os::detach_pid(child_pid).is_empty() {
            self.log(&format!("cgroup 迁移失败：smbd 启动进程 pid={child_pid}"));
        }
        let result = child.wait()?;
        if !result.success() {
            self.halt()?;
            return Err(format!("smbd 启动失败：{result}").into());
        }
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            if self.ready(c)? {
                break;
            }
            if Instant::now() >= deadline {
                self.halt()?;
                return Err("smbd 未持有全部配置的监听 socket".into());
            }
            let mut p = [libc::pollfd {
                fd: events.as_raw_fd(),
                events: libc::POLLIN,
                revents: 0,
            }];
            os::poll(
                &mut p,
                deadline
                    .saturating_duration_since(Instant::now())
                    .as_millis()
                    .max(1) as i32,
            )?;
            os::drain(&events);
        }
        self.detach_servers()?;
        self.ensure_wsd(c);
        self.ensure_netbios(c);
        self.finish_boot_wait();
        c.insert("ENABLED".into(), "1".into());
        config::save(&self.cfg(), c)?;
        for f in ["pending_auth_start"] {
            let _ = fs::remove_file(self.rt.join(f));
        }
        config::atomic(
            &self.rt.join("interface_key"),
            os::key(&os::network()?).as_bytes(),
            0o600,
        )?;
        config::atomic(
            &self.rt.join("applied_config.json"),
            serde_json::to_string(c)?.as_bytes(),
            0o600,
        )?;
        self.clear_network_wait();
        self.log("START 就绪：已验证监听 socket 归属");
        self.notify_state(c, true);
        Ok(())
    }
    fn stop(&self, c: &mut Config) -> Result<()> {
        let was_running = self.pids().map(|p| !p.is_empty()).unwrap_or(false);
        let was_waiting = self.network_wait_marker().exists()
            || self.auto_reconnect_wait_marker().exists();
        let was_active = was_running || was_waiting || c["ENABLED"] == "1";
        self.halt()?;
        self.clear_boot_wait();
        self.clear_network_wait();
        c.insert("ENABLED".into(), "0".into());
        config::save(&self.cfg(), c)?;
        let _ = fs::remove_file(self.rt.join("interface_key"));
        for f in ["pending_auth_start"] {
            let _ = fs::remove_file(self.rt.join(f));
        }
        if was_active {
            self.notify_state(c, false);
        }
        Ok(())
    }
    fn selfcheck(&self) -> Result<()> {
        self.load()
            .map_err(|e| format!("配置校验失败：{e}"))?;
        let _pid =
            os::fd(unsafe { libc::syscall(libc::SYS_pidfd_open, std::process::id(), 0) as i32 })
                .map_err(|e| {
                    format!("需要 pidfd 支持（内核/回移植及 root 策略）：{e}")
                })?;
        if unsafe {
            libc::syscall(
                libc::SYS_pidfd_send_signal,
                _pid.as_raw_fd(),
                0,
                std::ptr::null::<libc::siginfo_t>(),
                0,
            )
        } < 0
        {
            return Err(format!(
                "pidfd_send_signal 不可用：{}",
                std::io::Error::last_os_error()
            )
            .into());
        }
        let _net = os::netlink().map_err(|e| format!("rtnetlink 检查失败：{e}"))?;
        let _notify =
            os::inotify(&[&self.data]).map_err(|e| format!("inotify 检查失败：{e}"))?;
        Ok(())
    }
    fn retire_legacy(&self, module: &Path) -> Result<()> {
        let lock = self.rt.join("network_watch.lock");
        // Upgrade-only compatibility. Shell watcher and its netwatch ELF are no
        // longer shipped; wait on pidfds instead of the old sleep/recheck loop.
        for (record, argument) in [
            ("netwatch_pid", module.join("bin/netwatch")),
            ("pid", module.join("network_watch.sh")),
        ] {
            let pid = fs::read_to_string(lock.join(record))
                .unwrap_or_default()
                .trim()
                .parse::<i32>()
                .unwrap_or(0);
            if pid <= 1 {
                continue;
            }
            let cmd = fs::read(format!("/proc/{pid}/cmdline")).unwrap_or_default();
            if !cmd
                .split(|b| *b == 0)
                .any(|v| v == argument.as_os_str().as_encoded_bytes())
            {
                continue;
            }
            let Ok(exe) = fs::read_link(format!("/proc/{pid}/exe")) else {
                continue;
            };
            let ps: Vec<_> = os::processes(&[exe])?
                .into_iter()
                .filter(|p| {
                    p.pid == pid
                        && fs::read(format!("/proc/{pid}/cmdline")).ok().as_ref() == Some(&cmd)
                })
                .collect();
            os::terminate(&ps)?;
        }
        if lock.exists() {
            fs::remove_dir_all(lock)?;
        }
        Ok(())
    }
    fn wait_boot(&self) -> Result<()> {
        storage::wait_equals("sys.boot_completed", "1", Duration::from_secs(120))
    }
    fn clean_legacy_watch_lock(&self) {
        let lock = self.rt.join("watch.lock");
        if lock.is_dir() {
            if let Err(e) = fs::remove_dir_all(&lock) {
                self.log(&format!("清理旧版监听锁失败：{e}"));
            }
        }
    }
    fn ensure_watcher(&self, c: &mut Config) -> Result<()> {
        if c["ENABLED"] != "1" {
            return Ok(());
        }
        if let Err(error) = watch::ensure(self) {
            self.log(&format!("监听器启动失败：{error}"));
            self.stop(c)?;
            let _ = watch::stop(self);
            self.card()?;
            return Err(error);
        }
        Ok(())
    }
    fn spawn_device_name_boot(&self) -> Result<()> {
        if !device_name::should_attempt(&self.load()?) {
            return Ok(());
        }
        let mut command = Command::new(std::env::current_exe()?);
        command
            .arg("device-name-boot")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        os::setsid(&mut command);
        let child = command.spawn()?;
        let pid = child.id() as i32;
        if os::detach_pid(pid).is_empty() {
            self.log(&format!("设备名称同步 cgroup 迁移失败：pid={pid}"));
        }
        Ok(())
    }
    fn start_or_reset(&self, c: &mut Config) -> Result<()> {
        if let Err(error) = self.start(c) {
            self.log(&format!("启动失败，已复位：{error}"));
            let _ = self.stop(c);
            let _ = watch::stop(self);
            let _ = self.card();
            return Err(error);
        }
        Ok(())
    }
    fn dispatch(&self, cmd: &str, args: &[String]) -> Result<()> {
        match cmd {
            "retire-legacy" => {
                self.retire_legacy(Path::new(args.first().ok_or("缺少旧模块路径")?))?
            }
            // Keep read-only status queries serialized with lifecycle changes.
            // App::status() itself is called by card() while the caller already
            // holds this lock, so the lock belongs at the command boundary.
            "status" => {
                let _lock = self.lock()?;
                println!("{}", self.status()?);
            }
            "status_text" | "diagnose" => {
                let _lock = self.lock()?;
                println!("{}", serde_json::to_string_pretty(&self.status()?)?)
            }
            "get_config" => {
                let mut c = config::with_legacy_aliases(&self.load()?)?;
                c.insert(
                    "PASSWORD_SET".into(),
                    if self.password() { "1" } else { "0" }.into(),
                );
                println!("{}", serde_json::to_string(&c)?);
            }
            "is_running" => {
                let _lock = self.lock()?;
                if !self.ready(&self.load()?)? {
                    return Err("SMB 服务尚未就绪".into());
                }
            }
            "interface_key" => println!("{}", os::key(&os::network()?)),
            "trusted_lan" => {
                for (i, a) in os::network()? {
                    println!("{i} {a}")
                }
            }
            "conf" => print!(
                "{}",
                fs::read_to_string(self.rt.join("smb.conf")).unwrap_or_default()
            ),
            "log" => {
                for n in [
                    "module.log",
                    "module.log.1",
                    "smbd.log",
                    "log.smbd",
                    "log.smbd.old",
                    "log.rpcd_classic",
                    "log.rpcd_lsad",
                    "log.rpcd_winreg",
                    "log.samba-dcerpcd",
                    "smbd.stderr.log",
                    "nmbd.log",
                    "nmbd.stdout.log",
                    "nmbd.stderr.log",
                    "wsdd2.stdout.log",
                    "wsdd2.stderr.log",
                    "wsdlock.log",
                ] {
                    println!("===== {n} =====");
                    let s = fs::read_to_string(self.rt.join("log").join(n)).unwrap_or_default();
                    let lines: Vec<_> = s.lines().collect();
                    for l in lines.iter().skip(lines.len().saturating_sub(250)) {
                        println!("{l}")
                    }
                }
            }
            "watch" => return watch::run(self),
            "watch-stop" => return watch::stop(self),
            "hot-quiesce" => {
                // Called by the staged executable before KSU renames the live
                // module directory. Stop only the fixed live module's processes
                // and preserve the persisted ENABLED state for hot-activate.
                let old = App {
                    module: self.live_module_directory(),
                    data: self.data.clone(),
                    rt: self.rt.clone(),
                };
                watch::stop(&old)?;
                let _lock = old.lock()?;
                return old.halt();
            }
            "hot-activate" => {
                self.selfcheck()?;
                {
                    let _lock = self.lock()?;
                    self.prepare_logs()?;
                }
                // Preserve ENABLED exactly, including a deliberately stopped
                // service. hotinstall.sh starts the watcher when needed.
                return watch::reconcile(self).map(|_| ());
            }
            "device-name-boot" => return device_name::wait_boot_and_sync(self),
            "device-name-sync" => {
                let _lock = self.lock()?;
                let c = self.load()?;
                let result = device_name::sync(self, &c);
                match result {
                    device_name::SyncResult::Applied => println!("DEVICE_NAME_SYNCED"),
                    device_name::SyncResult::Invalid => println!("DEVICE_NAME_INVALID"),
                    device_name::SyncResult::Failed => println!("DEVICE_NAME_SYNC_FAILED"),
                    device_name::SyncResult::Skipped => println!("DEVICE_NAME_SKIPPED"),
                }
                return Ok(());
            }
            "selfcheck" => {
                self.selfcheck()?;
                println!("检查通过：pidfd/rtnetlink/inotify");
            }
            "logs-prepare" => {
                let _lock = self.lock()?;
                self.prepare_logs()?;
                println!("启动日志已准备");
            }
            "boot" => {
                self.clean_legacy_watch_lock();
                self.clear_network_wait();
                {
                    let _lock = self.lock()?;
                    self.prepare_logs()?;
                }
                if let Err(error) = self.spawn_device_name_boot() {
                    self.log(&format!("设备名称同步启动失败：{error}"));
                }
                let auto_start = self.load()?["AUTO_START"] == "1";
                config::atomic(
                    &self.rt.join("boot_auto_start"),
                    if auto_start { b"1" } else { b"0" },
                    0o600,
                )?;
                if !auto_start {
                    let _lock = self.lock()?;
                    let mut c = self.load()?;
                    self.stop(&mut c)?;
                    watch::stop(self)?;
                    self.card()?;
                    return Ok(());
                }
                self.selfcheck()?;
                self.wait_boot()?;
                let _lock = self.lock()?;
                let mut c = self.load()?;
                let network_ready = !os::network()?.is_empty();
                let shares_ready = self.shares_ready(&c)?;
                if !network_ready || !shares_ready {
                    config::atomic(&self.boot_wait_marker(), b"1", 0o600)?;
                    c.insert("ENABLED".into(), "1".into());
                    config::save(&self.cfg(), &c)?;
                    self.card()?;
                    self.ensure_watcher(&mut c)?;
                    self.log(&format!(
                        "开机等待：可信局域网={network_ready}，共享存储就绪={shares_ready}"
                    ));
                    return Ok(());
                }
                self.start_or_reset(&mut c)?;
                self.card()?;
                self.ensure_watcher(&mut c)?;
                return Ok(());
            }
            "refresh_card" => {
                let _lock = self.lock()?;
                self.card()?
            }
            "start" | "stop" | "restart" | "suspend_network" | "set_config" | "save_restart"
            | "set_password_hex" => {
                let _lock = self.lock()?;
                let mut c = self.load()?;
                let old_name = c["NETBIOS_NAME"].clone();
                let old_sync = c["DEVICE_NAME_SYNC"].clone();
                let mut preserve_watcher = false;
                match cmd {
                    "start" => self.start_or_reset(&mut c)?,
                    "stop" | "suspend_network" => {
                        self.stop(&mut c)?;
                        watch::stop(self)?;
                    }
                    "restart" => {
                        self.halt()?;
                        watch::stop(self)?;
                        self.start_or_reset(&mut c)?;
                    }
                    "set_config" | "save_restart" => {
                        let notify_was = c["NOTIFY_ENABLED"].clone();
                        config::update(&mut c, args)?;
                        config::save(&self.cfg(), &c)?;
                        self.usermap(&c)?;
                        if cmd == "save_restart" {
                            if c["AUTH_MODE"] == "user" && !self.password() {
                                let was_running =
                                    self.pids().map(|p| !p.is_empty()).unwrap_or(false);
                                self.halt()?;
                                watch::stop(self)?;
                                config::atomic(&self.rt.join("pending_auth_start"), b"1", 0o600)?;
                                c.insert("ENABLED".into(), "1".into());
                                config::save(&self.cfg(), &c)?;
                                if was_running {
                                    self.notify_state(&c, false);
                                }
                                println!("AUTH_PASSWORD_REQUIRED");
                            } else {
                                self.halt()?;
                                watch::stop(self)?;
                                self.start_or_reset(&mut c)?;
                            }
                        } else if notify_was == "0" && c["NOTIFY_ENABLED"] == "1" {
                            let running = self.pids().map(|p| !p.is_empty()).unwrap_or(false);
                            if running {
                                self.notify_state(&c, true);
                            }
                        }
                    }
                    "set_password_hex" => {
                        let hex = args.first().ok_or("缺少密码")?;
                        let hash = password::nt_hash(hex)?;
                        let now = std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)?
                            .as_secs();
                        config::atomic(&self.rt.join("private/smbpasswd"),format!("root:0:XXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX:{}:[U          ]:LCT-{:08X}:\n",hash.to_uppercase(),now).as_bytes(),0o600)?;
                        self.usermap(&c)?;
                        let waiting_auth = self.rt.join("pending_auth_start").exists();
                        let running = !self.pids()?.is_empty();
                        if c["AUTH_MODE"] == "user" && (waiting_auth || running) {
                            if waiting_auth
                                && !running
                                && c["AUTO_RECONNECT"] == "0"
                                && os::network()?.is_empty()
                            {
                                // The auth wait was already converted into a
                                // pending start before AUTO_RECONNECT was turned
                                // off. Keep the watcher and wait for the network.
                                preserve_watcher = true;
                                self.log("密码已设置：保留 watcher，继续等待可信网络");
                            } else {
                                self.halt()?;
                                watch::stop(self)?;
                                self.start_or_reset(&mut c)?;
                            }
                        }
                    }
                    _ => unreachable!(),
                };
                let ensure_watcher = c["ENABLED"] == "1"
                    && !preserve_watcher
                    && matches!(
                        cmd,
                        "start" | "restart" | "save_restart" | "set_password_hex"
                    );
                if c["DEVICE_NAME_SYNC"] == "1"
                    && (old_name != c["NETBIOS_NAME"]
                        || old_sync != c["DEVICE_NAME_SYNC"])
                {
                    match device_name::sync(self, &c) {
                        device_name::SyncResult::Applied => {
                            println!("DEVICE_NAME_SYNCED")
                        }
                        device_name::SyncResult::Invalid => {
                            println!("DEVICE_NAME_INVALID")
                        }
                        device_name::SyncResult::Failed => {
                            println!("DEVICE_NAME_SYNC_FAILED")
                        }
                        device_name::SyncResult::Skipped => {}
                    }
                }
                self.card()?;
                if ensure_watcher {
                    self.ensure_watcher(&mut c)?;
                }
                println!("完成");
            }
            _ => return Err(format!("未知命令：{cmd}").into()),
        }
        Ok(())
    }
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|s| s == "--version") {
        println!("smbctl {} rust", env!("CARGO_PKG_VERSION"));
        return;
    }
    // Property waiting creates no module state or runtime files.
    let result = if args.first().is_some_and(|s| s == "propwait") {
        (|| -> Result<()> {
            if args.len() != 4 && args.len() != 5 {
                return Err("用法：smbctl propwait equals 名称 期望值 [超时毫秒]".into());
            }
            if args[1] != "equals" {
                return Err("缺少 equals 参数".into());
            }
            let timeout = args
                .get(4)
                .map(|s| s.parse::<u64>())
                .transpose()?
                .unwrap_or(120_000);
            storage::wait_equals(&args[2], &args[3], Duration::from_millis(timeout))
        })()
    } else {
        App::new().and_then(|a| {
            a.dispatch(
                args.first().map(String::as_str).unwrap_or("status"),
                args.get(1..).unwrap_or(&[]),
            )
        })
    };
    if let Err(e) = result {
        eprintln!("smbctl: {e}");
        std::process::exit(1)
    }
}
