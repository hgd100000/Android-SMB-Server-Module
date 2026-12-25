use crate::{config::Config, os, App, Result, WSD_LOCK_CLASS};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
    process::{Command, Stdio},
    time::{Duration, Instant},
};

impl App {
    pub(crate) fn wsd_pids(&self) -> Result<Vec<os::Process>> {
        os::processes(&[self.bin("wsdd2")])
    }
    pub(crate) fn netbios_pids(&self) -> Result<Vec<os::Process>> {
        os::processes(&[self.bin("nmbd")])
    }
    pub(crate) fn wsd_lock_native_pids(&self) -> Result<Vec<os::Process>> {
        os::processes(&[self.bin("smbwsdlock")])
    }
    pub(crate) fn wsd_lock_java_pids(&self) -> Result<Vec<os::Process>> {
        os::processes_cmdline(WSD_LOCK_CLASS)
    }
    pub(crate) fn wsd_lock_pids(&self) -> Result<Vec<os::Process>> {
        let mut pids = self.wsd_lock_native_pids()?;
        pids.extend(self.wsd_lock_java_pids()?);
        Ok(pids)
    }
    pub(crate) fn ensure_wsd(&self, c: &Config) {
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
    pub(crate) fn ensure_netbios(&self, c: &Config) {
        if c["NETBIOS_ENABLED"] != "1" {
            return;
        }
        if let Err(error) = self.start_netbios(c) {
            self.log(&format!("NetBIOS 启动失败：{error}"));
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
    pub(crate) fn wsd_interface(&self, pid: i32) -> Option<String> {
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
}
