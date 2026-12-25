#![recursion_limit = "256"]

mod config;
mod device_name;
mod fuse_refresh;
mod logs;
mod media_scan;
mod os;
mod password;
mod storage;
mod watch;
use config::Config;
use std::{
    collections::{BTreeMap, BTreeSet},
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

fn render_template(template: &str, values: &[(&str, String)]) -> Result<String> {
    let mut out = String::new();
    let mut chars = template.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '$' {
            out.push(ch);
            continue;
        }
        let mut key = String::new();
        while chars
            .peek()
            .is_some_and(|c| c.is_ascii_alphanumeric() || *c == '_')
        {
            key.push(chars.next().unwrap());
        }
        out.push_str(
            &values
                .iter()
                .find(|(k, _)| *k == key)
                .ok_or_else(|| format!("模板缺少占位符 {key}"))?
                .1,
        );
    }
    Ok(out)
}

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
    fn wsd_pids(&self) -> Result<Vec<os::Process>> {
        os::processes(&[self.bin("wsdd2")])
    }
    fn netbios_pids(&self) -> Result<Vec<os::Process>> {
        os::processes(&[self.bin("nmbd")])
    }
    fn wsd_lock_native_pids(&self) -> Result<Vec<os::Process>> {
        os::processes(&[self.bin("smbwsdlock")])
    }
    fn wsd_lock_java_pids(&self) -> Result<Vec<os::Process>> {
        os::processes_cmdline(WSD_LOCK_CLASS)
    }
    fn wsd_lock_pids(&self) -> Result<Vec<os::Process>> {
        let mut pids = self.wsd_lock_native_pids()?;
        pids.extend(self.wsd_lock_java_pids()?);
        Ok(pids)
    }
    fn ensure_wsd(&self, c: &Config) {
        if c["WSD_ENABLED"] != "1" {
            return;
        }
        if let Err(error) = self.start_wsd_lock() {
            self.log(&format!("WSD 多播锁启动失败：{error}"));
        }
        if let Err(error) = self.start_wsd(c) {
            self.log(&format!("WSD 启动失败：{error}"));
        }
    }
    fn ensure_netbios(&self, c: &Config) {
        if c["NETBIOS_ENABLED"] != "1" {
            return;
        }
        if let Err(error) = self.start_netbios(c) {
            self.log(&format!("NetBIOS 启动失败：{error}"));
        }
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
    fn start_wsd_lock(&self) -> Result<()> {
        if !self.wsd_lock_pids()?.is_empty() {
            return Ok(());
        }
        if Path::new("/system/lib64/libbinder_ndk.so").is_file() {
            match self.start_wsd_lock_native() {
                Ok(()) => return Ok(()),
                Err(error) => {
                    self.log(&format!("原生 WSD 多播锁失败，改用兼容模式：{error}"));
                    let lingering = self.wsd_lock_native_pids()?;
                    if !lingering.is_empty() {
                        let _ = os::terminate(&lingering);
                    }
                }
            }
        }
        self.start_wsd_lock_java()
    }
    fn start_wsd_lock_native(&self) -> Result<()> {
        let binary = self.bin("smbwsdlock");
        if !binary.is_file() {
            return Err("缺少 bin/smbwsdlock".into());
        }
        let log = self.rt.join("log/wsdlock.log");
        fs::write(&log, b"")?;
        let script = "trap '' HUP\n\"$1\" </dev/null >\"$2\" 2>&1 &";
        let mut command = Command::new("/system/bin/sh");
        command
            .arg("-c")
            .arg(script)
            .arg("wsd-lock-native")
            .arg(&binary)
            .arg(&log)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let mut child = command.spawn()?;
        let status = child.wait()?;
        if !status.success() {
            return Err(format!("原生多播锁启动壳退出：{status}").into());
        }
        let process = self.wait_wsd_lock(&log)?;
        self.log(&format!("WSD 原生多播锁已启动 pid={}", process.pid));
        Ok(())
    }
    fn start_wsd_lock_java(&self) -> Result<()> {
        let dex = self.bin("smbwsdlock.dex");
        if !dex.is_file() {
            return Err("缺少 bin/smbwsdlock.dex".into());
        }
        let log = self.rt.join("log/wsdlock.log");
        fs::write(&log, b"")?;
        let script = "trap '' HUP\nCLASSPATH=\"$1\" /system/bin/app_process /system/bin \"$2\" </dev/null >\"$3\" 2>&1 &";
        let mut command = Command::new("/system/bin/sh");
        command
            .arg("-c")
            .arg(script)
            .arg("wsd-lock")
            .arg(&dex)
            .arg(WSD_LOCK_CLASS)
            .arg(&log)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let mut child = command.spawn()?;
        let status = child.wait()?;
        if !status.success() {
            return Err(format!("多播锁启动壳退出：{status}").into());
        }
        let process = self.wait_wsd_lock(&log)?;
        self.log(&format!("WSD 兼容多播锁已启动 pid={}", process.pid));
        Ok(())
    }
    fn wait_wsd_lock(&self, log: &Path) -> Result<os::Process> {
        let deadline = Instant::now() + Duration::from_secs(3);
        loop {
            let output = fs::read_to_string(&log).unwrap_or_default();
            if let Some(process) = self.wsd_lock_pids()?.into_iter().next() {
                if output.contains("SMB_WSD_LOCK_ACQUIRED") {
                    return Ok(process);
                }
            }
            if Instant::now() >= deadline {
                let detail = output.lines().last().unwrap_or("");
                return Err(format!("多播锁辅助进程未就绪：{detail}").into());
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }
    fn start_wsd(&self, c: &Config) -> Result<()> {
        if c["WSD_ENABLED"] != "1" {
            return Ok(());
        }
        let binary = self.bin("wsdd2");
        if !binary.is_file() {
            return Err("缺少 bin/wsdd2".into());
        }
        let network = os::network()?;
        if network.is_empty() {
            return Err("没有可绑定的可信任局域网".into());
        }
        let wanted: BTreeSet<String> = network.into_iter().map(|(iface, _)| iface).collect();
        let running = self.wsd_pids()?;
        let mut by_interface: BTreeMap<String, Vec<os::Process>> = BTreeMap::new();
        for process in running {
            if let Some(iface) = self.wsd_interface(process.pid) {
                by_interface.entry(iface).or_default().push(process);
            }
        }
        if by_interface.keys().cloned().collect::<BTreeSet<_>>() == wanted {
            return Ok(());
        }
        for (iface, processes) in &by_interface {
            if !wanted.contains(iface) {
                os::terminate(processes)?;
            }
        }
        for iface in &wanted {
            if !by_interface.contains_key(iface) {
                self.start_wsd_on(&binary, c, iface)?;
            }
        }
        Ok(())
    }
    fn wsd_interface(&self, pid: i32) -> Option<String> {
        let args = os::cmdline_args(pid).ok()?;
        args.windows(2)
            .find(|pair| pair[0] == "-i")
            .map(|pair| pair[1].clone())
    }
    fn start_wsd_on(&self, binary: &Path, c: &Config, iface: &str) -> Result<()> {
        let stdout = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.rt.join("log/wsdd2.stdout.log"))?;
        let stderr = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.rt.join("log/wsdd2.stderr.log"))?;
        let mut command = Command::new(&binary);
        command
            .args(["-d", "-4", "-i"])
            .arg(iface)
            .arg("-H")
            .arg(&c["NETBIOS_NAME"])
            .arg("-N")
            .arg(&c["NETBIOS_NAME"])
            .arg("-G")
            .arg(&c["WORKGROUP"])
            .stdout(stdout)
            .stderr(stderr);
        let mut child = command.spawn()?;
        let status = child.wait()?;
        if !status.success() {
            return Err(format!("wsdd2 父进程退出：{status}").into());
        }
        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            if let Some(process) = self
                .wsd_pids()?
                .into_iter()
                .find(|process| self.wsd_interface(process.pid).as_deref() == Some(iface))
            {
                self.log(&format!(
                    "WSD 已启动 pid={} iface={iface}",
                    process.pid
                ));
                return Ok(());
            }
            if Instant::now() >= deadline {
                return Err("wsdd2 未启动".into());
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }
    fn start_netbios(&self, c: &Config) -> Result<()> {
        if c["NETBIOS_ENABLED"] != "1" || !self.netbios_pids()?.is_empty() {
            return Ok(());
        }
        let binary = self.bin("nmbd");
        if !binary.is_file() {
            return Err("缺少 bin/nmbd".into());
        }
        fs::create_dir_all(self.rt.join("nmbd"))?;
        let log_path = self.rt.join("log/nmbd.log");
        let stdout = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.rt.join("log/nmbd.stdout.log"))?;
        let stderr = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.rt.join("log/nmbd.stderr.log"))?;
        let mut command = Command::new(&binary);
        command
            .arg(format!("--configfile={}", self.rt.join("smb.conf").display()))
            .arg("--option")
            .arg(format!("log file={}", log_path.display()))
            .arg("-D")
            .env("ANDROID_SMB_LIBEXECDIR", self.module.join("bin"))
            .env("ANDROID_SMB_LOGFILEBASE", self.rt.join("log"))
            .env("TMPDIR", self.rt.join("tmp"))
            .stdout(stdout)
            .stderr(stderr);
        os::setsid(&mut command);
        let mut child = command.spawn()?;
        let status = child.wait()?;
        if !status.success() {
            return Err(format!("nmbd 父进程退出：{status}").into());
        }
        let deadline = Instant::now() + Duration::from_secs(3);
        loop {
            if let Some(process) = self.netbios_pids()?.first() {
                if os::detach_pid(process.pid).is_empty() {
                    self.log(&format!("cgroup 迁移失败：nmbd pid={}", process.pid));
                }
                self.log(&format!("NetBIOS 已启动 pid={}", process.pid));
                return Ok(());
            }
            if Instant::now() >= deadline {
                return Err("nmbd 未启动".into());
            }
            std::thread::sleep(Duration::from_millis(50));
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
    fn version(&self, name: &str) -> String {
        let binary = self.bin(name);
        let stamp = fs::metadata(&binary)
            .ok()
            .and_then(|m| {
                Some(format!(
                    "{}:{}",
                    m.len(),
                    m.modified()
                        .ok()?
                        .duration_since(std::time::UNIX_EPOCH)
                        .ok()?
                        .as_nanos()
                ))
            })
            .unwrap_or_default();
        let cache = self.rt.join(format!("cache/{name}-rust-version"));
        if let Ok(s) = fs::read_to_string(&cache) {
            if let Some((key, v)) = s.split_once('\n') {
                if key == stamp {
                    return v.into();
                }
            }
        }
        let v = Command::new(binary)
            .arg("-V")
            .output()
            .ok()
            .map(|o| {
                String::from_utf8_lossy(&o.stdout)
                    .lines()
                    .next()
                    .unwrap_or("")
                    .to_string()
            })
            .unwrap_or_default();
        let _ = config::atomic(&cache, format!("{stamp}\n{v}").as_bytes(), 0o600);
        v
    }
    fn status(&self) -> Result<serde_json::Value> {
        let c = self.load()?;
        let share_list = config::shares(&c)?;
        let first = share_list
            .iter()
            .find(|share| share.enabled)
            .or_else(|| share_list.first())
            .ok_or("配置中没有共享")?;
        let active_share_count = share_list.iter().filter(|share| share.enabled).count();
        let n = os::network()?;
        let ps = self.pids()?;
        let running = self.ready_with(&c, &n, &ps);
        let lock_native = !self.wsd_lock_native_pids()?.is_empty();
        let lock_java = !self.wsd_lock_java_pids()?.is_empty();
        let wsd_pids = self.wsd_pids()?;
        let wsd_interfaces = wsd_pids
            .iter()
            .filter_map(|process| self.wsd_interface(process.pid))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        let waiting_storage = c["ENABLED"] == "1" && !self.shares_ready(&c)?;
        let waiting_network = c["ENABLED"] == "1" && n.is_empty();
        let share_addresses = |name: &str| {
            n.iter()
                .map(|(_, a)| {
                    format!("smb://{}/{}/", a.split('/').next().unwrap_or(""), name)
                })
                .collect::<Vec<_>>()
                .join(" ")
        };
        let mode = if c["AUTH_MODE"] == "guest" {
            "匿名模式"
        } else {
            "账号密码"
        };
        let shares = share_list
            .iter()
            .map(|share| {
                let read_only = if share.read_only { "1" } else { "0" };
                serde_json::json!({
                    "name": share.name.clone(),
                    "path": share.path.clone(),
                    "effectivePath": self.effective_path(&share.path),
                    "readOnly": read_only,
                    "enabled": if share.enabled { "1" } else { "0" },
                    "addresses": if share.enabled {
                        share_addresses(&share.name)
                    } else {
                        String::new()
                    }
                })
            })
            .collect::<Vec<_>>();
        let addresses = if first.enabled {
            share_addresses(&first.name)
        } else {
            String::new()
        };
        let first_read_only = if first.read_only { "1" } else { "0" };
        let lan_ips = n
            .iter()
            .map(|(_, a)| a.split('/').next().unwrap_or(""))
            .collect::<Vec<_>>()
            .join(" ");
        let effective_interfaces = os::interfaces(&c, &n);
        let mut interface_details = Vec::new();
        for (name, address) in &n {
            interface_details.push(serde_json::json!({
                "name": name,
                "address": address,
                "kind": os::interface_kind(name),
                "included": c["BIND_INTERFACES"] != "1"
                    || effective_interfaces.iter().any(|item| item == address)
            }));
        }
        Ok(serde_json::json!({
            "running": running,
            "processRunning": !ps.is_empty(),
            "waitingStorage": waiting_storage,
            "waitingNetwork": waiting_network,
            "pid": ps.iter().map(|p| p.pid.to_string()).collect::<Vec<_>>().join(" "),
            "version": self.version("smbd"),
            "sharePath": first.path.clone(),
            "effectiveSharePath": self.effective_path(&first.path),
            "shareName": first.name.clone(),
            "shareCount": share_list.len(),
            "activeShareCount": active_share_count,
            "shares": shares,
            "readOnly": first_read_only,
            "guest": c["AUTH_MODE"]=="guest",
            "authMode": c["AUTH_MODE"],
            "authLabel": mode,
            "smbUsername": c["SMB_USERNAME"],
            "passwordSet": self.password(),
            "minProtocol": c["MIN_PROTOCOL"],
            "maxProtocol": c["MAX_PROTOCOL"],
            "effectiveMinProtocol": c["MIN_PROTOCOL"],
            "effectiveMaxProtocol": c["MAX_PROTOCOL"],
            "bindInterfaces": c["BIND_INTERFACES"],
            "port": c["PORT"],
            "interfaces": effective_interfaces.join(" "),
            "interfaceDetails": interface_details,
            "trustedLanInterfaces": os::key(&n),
            "lanGuard": true,
            "networkWatchMode": "rust-rtnetlink-inotify-pidfd",
            "wsdEnabled": c["WSD_ENABLED"],
            "wsdRunning": !wsd_pids.is_empty(),
            "wsdInterfaces": wsd_interfaces,
            "netbiosEnabled": c["NETBIOS_ENABLED"],
            "netbiosName": c["NETBIOS_NAME"],
            "netbiosRunning": !self.netbios_pids()?.is_empty(),
            "wsdLockRunning": lock_native || lock_java,
            "wsdLockMode": if lock_native { "native" } else if lock_java { "java" } else { "" },
            "changeNotify": true,
            "kernelChangeNotify": true,
            "smb3DirectoryLeases": false,
            "netwatchVersion": concat!("smbctl ", env!("CARGO_PKG_VERSION")),
            "addresses": addresses,
            "lanIps": lan_ips,
            "configPath": self.cfg(),
            "confPath": self.rt.join("smb.conf")
        }))
    }
    fn card(&self) -> Result<()> {
        let s = self.status()?;
        let p = self.module.join("module.prop");
        if !p.exists() {
            return Ok(());
        }
        let state = if s["running"] == true {
            "运行中"
        } else if s["waitingStorage"] == true && s["waitingNetwork"] == true {
            "等待网络与用户解锁"
        } else if s["waitingStorage"] == true {
            "等待用户解锁／存储解密"
        } else if s["waitingNetwork"] == true {
            "等待可信局域网"
        } else {
            "已停止"
        };
        let lan_ips = s["lanIps"].as_str().unwrap_or("");
        let address_desc = if lan_ips.is_empty() {
            "无"
        } else {
            lan_ips
        };
        let desc = format!(
            "description=状态：{state}｜地址：{address_desc}｜模式：{}",
            s["authLabel"].as_str().unwrap_or("")
        );
        let old = fs::read_to_string(&p)?;
        let new = old
            .lines()
            .map(|l| {
                if l.starts_with("description=") {
                    desc.as_str()
                } else {
                    l
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
            + "\n";
        if new != old {
            config::atomic(&p, new.as_bytes(), 0o644)?
        }
        Ok(())
    }
    fn usermap(&self, c: &Config) -> Result<()> {
        config::atomic(
            &self.rt.join("private/username.map"),
            format!("!root = {}\n", c["SMB_USERNAME"]).as_bytes(),
            0o600,
        )
    }
    fn conf(&self, c: &Config) -> Result<()> {
        let iface = os::interfaces(c, &os::network()?);
        if iface.len() < 2 {
            return Err("没有可绑定的可信任局域网".into());
        }
        if c["AUTH_MODE"] == "user" && !self.password() {
            return Err("AUTH_PASSWORD_REQUIRED".into());
        }
        self.usermap(c)?;
        let shares = config::shares(c)?
            .into_iter()
            .filter(|share| share.enabled)
            .collect::<Vec<_>>();
        // Android's /sdcard alias may be dangling during early boot even while
        // the backing /data/media/0 directory is already available.
        let mut prepared = Vec::with_capacity(shares.len());
        for share in &shares {
            let effective = self.effective_path(&share.path);
            fs::create_dir_all(&effective)
                .map_err(|e| format!("准备共享路径 {effective} 失败：{e}"))?;
            prepared.push((share, effective));
        }
        let values: Vec<(&str, String)> = vec![
            ("WORKGROUP", c["WORKGROUP"].clone()),
            ("NETBIOS_NAME", c["NETBIOS_NAME"].clone()),
            (
                "disable_netbios",
                if c["NETBIOS_ENABLED"] == "1" {
                    "no"
                } else {
                    "yes"
                }
                .into(),
            ),
            ("PORT", c["PORT"].clone()),
            ("iface", iface.join(" ")),
            (
                "bind",
                if c["BIND_INTERFACES"] == "1" {
                    "yes"
                } else {
                    "no"
                }
                .into(),
            ),
            ("effective_min", c["MIN_PROTOCOL"].clone()),
            ("effective_max", c["MAX_PROTOCOL"].clone()),
            ("signing_mode", "auto".into()),
            ("encrypt_mode", "off".into()),
            ("ntlm_mode", "ntlmv2-only".into()),
            ("receivefile_size", "0".into()),
            (
                "PASSDB",
                self.rt.join("private/smbpasswd").display().to_string(),
            ),
            (
                "USERMAP",
                self.rt.join("private/username.map").display().to_string(),
            ),
            ("LOGDIR", self.rt.join("log").display().to_string()),
            ("LOCKDIR", self.rt.join("lock").display().to_string()),
            ("STATEDIR", self.rt.join("state").display().to_string()),
            ("CACHEDIR", self.rt.join("cache").display().to_string()),
            ("PRIVATEDIR", self.rt.join("private").display().to_string()),
            ("PIDDIR", self.rt.join("run").display().to_string()),
            ("RUNTIME", self.rt.display().to_string()),
        ];
        // Expand template tokens once, never re-interpret dollar signs in user data.
        let (global_template, share_template) = if c["AUTH_MODE"] == "user" {
            (include_str!("user.conf"), include_str!("share-user.conf"))
        } else {
            (include_str!("guest.conf"), include_str!("share-guest.conf"))
        };
        let mut out = render_template(global_template, &values)?;
        for (share, effective) in prepared {
            let share_values: Vec<(&str, String)> = vec![
                ("SHARE_NAME", share.name.clone()),
                ("SHARE_PATH", effective),
                (
                    "READ_ONLY",
                    if share.read_only { "yes" } else { "no" }.into(),
                ),
                (
                    "WRITABLE",
                    if share.read_only { "no" } else { "yes" }.into(),
                ),
            ];
            out.push('\n');
            out.push_str(&render_template(share_template, &share_values)?);
        }
        config::atomic(&self.rt.join("smb.conf"), out.as_bytes(), 0o600)?;
        config::atomic(&self.rt.join("auth_mode"), c["AUTH_MODE"].as_bytes(), 0o600)?;
        Ok(())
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
