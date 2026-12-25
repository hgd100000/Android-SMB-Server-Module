use crate::{
    config::{self, Config},
    App, Result,
};
use std::{
    path::Path,
    process::{Command, Output},
    thread,
    time::Duration,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SyncResult {
    Skipped,
    Applied,
    Invalid,
    Failed,
}

/// Only a non-default WSD name is allowed to touch system device names.
pub fn should_attempt(c: &Config) -> bool {
    c["DEVICE_NAME_SYNC"] == "1" && !is_default_name(&c["NETBIOS_NAME"])
}

pub fn is_default_name(name: &str) -> bool {
    name.eq_ignore_ascii_case(config::DEFAULT_NETBIOS_NAME)
}

pub fn is_valid_hostname(name: &str) -> bool {
    let bytes = name.as_bytes();
    !bytes.is_empty()
        && bytes.len() <= 63
        && bytes.first() != Some(&b'-')
        && bytes.last() != Some(&b'-')
        && bytes
            .iter()
            .all(|b| b.is_ascii_alphanumeric() || *b == b'-')
}

fn error_text(output: &Output) -> String {
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    stderr
        .lines()
        .chain(stdout.lines())
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join(" / ")
}

fn run(program: &str, args: &[&str]) -> std::result::Result<Output, String> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|e| format!("{program} 无法执行：{e}"))?;
    if output.status.success() {
        Ok(output)
    } else {
        Err(format!(
            "{program} 执行失败：{}",
            if error_text(&output).is_empty() {
                output.status.to_string()
            } else {
                error_text(&output)
            }
        ))
    }
}

fn settings_get(namespace: &str, key: &str) -> Option<String> {
    let output = Command::new("/system/bin/settings")
        .args(["get", namespace, key])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let value = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if value.is_empty()
        || value == "null"
        || value.contains("Can't")
        || value.contains("Error")
    {
        None
    } else {
        Some(value)
    }
}

fn settings_put(namespace: &str, key: &str, value: &str) -> std::result::Result<(), String> {
    run("/system/bin/settings", &["put", namespace, key, value]).map(|_| ())
}

fn setprop(key: &str, value: &str) -> std::result::Result<(), String> {
    run("/system/bin/setprop", &[key, value]).map(|_| ())
}

fn resetprop_paths() -> &'static [&'static str] {
    &[
        "/data/adb/ksu/bin/resetprop",
        "/data/adb/ap/bin/resetprop",
        "/data/adb/magisk/resetprop",
        "resetprop",
    ]
}

fn resetprop(key: &str, value: &str) -> std::result::Result<(), String> {
    let mut last_error = String::new();
    for program in resetprop_paths() {
        if *program != "resetprop" && !Path::new(program).exists() {
            continue;
        }
        match Command::new(program).args(["-n", key, value]).output() {
            Ok(output) if output.status.success() => return Ok(()),
            Ok(output) => {
                last_error = format!(
                    "{program} 执行失败：{}",
                    if error_text(&output).is_empty() {
                        output.status.to_string()
                    } else {
                        error_text(&output)
                    }
                );
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                last_error = format!("{program} 不存在");
            }
            Err(error) => {
                last_error = format!("{program} 无法执行：{error}");
            }
        }
    }
    Err(if last_error.is_empty() {
        "resetprop 不可用".into()
    } else {
        last_error
    })
}

fn set_net_hostname(value: &str) -> std::result::Result<(), String> {
    match resetprop("net.hostname", value) {
        Ok(()) => Ok(()),
        Err(error) => setprop("net.hostname", value)
            .map_err(|fallback| format!("{error}；setprop 回退也失败：{fallback}")),
    }
}

pub fn wait_ready() -> bool {
    for attempt in 0..24 {
        if settings_get("global", "device_name").is_some() {
            return true;
        }
        if attempt < 23 {
            thread::sleep(Duration::from_secs(5));
        }
    }
    false
}

fn classify_sync(
    name: &str,
    applied: &[&str],
    core_errors: &[String],
    optional_errors: &[String],
) -> (SyncResult, String) {
    if core_errors.is_empty() {
        let mut msg = format!("设备名称同步完成：{name}（{}）", applied.join("、"));
        if !optional_errors.is_empty() {
            msg.push_str(&format!(
                "；可选厂商键未写入：{}",
                optional_errors.join("；")
            ));
        }
        (SyncResult::Applied, msg)
    } else {
        let mut msg = format!("设备名称同步失败：{}", core_errors.join("；"));
        if !optional_errors.is_empty() {
            msg.push_str(&format!(
                "；可选厂商键未写入：{}",
                optional_errors.join("；")
            ));
        }
        (SyncResult::Failed, msg)
    }
}

pub fn sync(app: &App, c: &Config) -> SyncResult {
    if c["DEVICE_NAME_SYNC"] != "1" {
        return SyncResult::Skipped;
    }
    let name = c["NETBIOS_NAME"].as_str();
    if is_default_name(name) {
        return SyncResult::Skipped;
    }
    if !is_valid_hostname(name) {
        app.log("设备名称同步跳过：WSD 设备名不是有效主机名");
        return SyncResult::Invalid;
    }

    let mut applied = Vec::new();
    let mut core_errors = Vec::new();
    let mut optional_errors = Vec::new();

    match settings_put("global", "device_name", name) {
        Ok(()) => applied.push("global device_name"),
        Err(error) => core_errors.push(error),
    }

    match settings_put("global", "revise_device_name", name) {
        Ok(()) => applied.push("global revise_device_name"),
        Err(error) => core_errors.push(error),
    }

    // Lenovo ZUI Settings reads the displayed "About" device name from here.
    match settings_put("system", "key_device_major_name", name) {
        Ok(()) => applied.push("system key_device_major_name"),
        Err(error) => optional_errors.push(format!("system key_device_major_name：{error}")),
    }

    // Keep Bluetooth's own name in sync with Settings.
    match settings_put("secure", "bluetooth_name", name) {
        Ok(()) => applied.push("secure bluetooth_name"),
        Err(error) => core_errors.push(error),
    }

    match resetprop("ro.vendor.oplus.market.enname", name) {
        Ok(()) => applied.push("ro.vendor.oplus.market.enname"),
        Err(error) => {
            optional_errors.push(format!("ro.vendor.oplus.market.enname：{error}"))
        }
    }

    match set_net_hostname(name) {
        Ok(()) => applied.push("net.hostname"),
        Err(error) => core_errors.push(error),
    }

    let (result, message) = classify_sync(name, &applied, &core_errors, &optional_errors);
    app.log(&message);
    result
}

pub fn wait_boot_and_sync(app: &App) -> Result<()> {
    let c = app.load()?;
    if !should_attempt(&c) {
        return Ok(());
    }
    if let Err(error) = app.wait_boot() {
        app.log(&format!("设备名称同步跳过：等待开机完成失败：{error}"));
        return Ok(());
    }
    std::thread::sleep(Duration::from_secs(3));
    if !wait_ready() {
        app.log("设备名称同步跳过：设置服务未就绪");
        return Ok(());
    }
    let _lock = app.lock()?;
    let c = app.load()?;
    if !should_attempt(&c) {
        return Ok(());
    }
    sync(app, &c);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_hostname_safe_names() {
        for name in ["AndroidSMB-Test", "ANDROIDSMB", "Phone-2"] {
            assert!(is_valid_hostname(name), "{name}");
        }
        for name in ["", "我的手机", "Phone 2", "-Phone", "Phone-", "a_b"] {
            assert!(!is_valid_hostname(name), "{name}");
        }
    }

    #[test]
    fn default_switch_does_not_attempt_sync() {
        let c = config::parse("").unwrap();
        assert!(!should_attempt(&c));
        let c = config::parse("DEVICE_NAME_SYNC=1\n").unwrap();
        assert!(!should_attempt(&c));
        let c =
            config::parse("DEVICE_NAME_SYNC=1\nNETBIOS_NAME=AndroidSMB-Test\n").unwrap();
        assert!(should_attempt(&c));
        let c = config::parse("NETBIOS_NAME=AndroidSMB-Test\n").unwrap();
        assert!(!should_attempt(&c));
        let c =
            config::parse("DEVICE_NAME_SYNC=1\nNETBIOS_NAME=androidsmb\n").unwrap();
        assert!(!should_attempt(&c));
    }

    #[test]
    fn optional_vendor_key_error_does_not_fail_sync() {
        let (result, msg) = classify_sync(
            "Phone-2",
            &["global device_name", "net.hostname"],
            &[],
            &["ro.vendor.oplus.market.enname：unsupported".into()],
        );
        assert_eq!(result, SyncResult::Applied);
        assert!(msg.contains("设备名称同步完成：Phone-2"));
        assert!(msg.contains("可选厂商键未写入"));

        let (result, msg) = classify_sync(
            "Phone-2",
            &["global device_name"],
            &["net.hostname error".into()],
            &[],
        );
        assert_eq!(result, SyncResult::Failed);
        assert!(msg.contains("设备名称同步失败"));
    }
}
