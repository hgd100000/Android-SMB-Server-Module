use crate::Result;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
    os::unix::fs::OpenOptionsExt,
    path::Path,
};
pub type Config = BTreeMap<String, String>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Share {
    pub name: String,
    pub path: String,
    pub read_only: bool,
    pub enabled: bool,
}

pub const DEFAULT_SHARE_NAME: &str = "InternalStorage";
pub const DEFAULT_SHARE_PATH: &str = "/storage/emulated/0";
pub const DEFAULT_NETBIOS_NAME: &str = "ANDROIDSMB";
pub const MAX_SHARES: usize = 32;

pub const DEFAULTS: &[(&str, &str)] = &[
    ("AUTO_START", "0"),
    ("AUTO_RECONNECT", "0"),
    ("ENABLED", "0"),
    ("NOTIFY_ENABLED", "0"),
    ("MIN_PROTOCOL", "SMB2_02"),
    ("MAX_PROTOCOL", "SMB3"),
    ("BIND_INTERFACES", "1"),
    ("INTERFACES_AUTO", "1"),
    ("EXTRA_INTERFACES", ""),
    ("PORT", "445"),
    ("NETBIOS_NAME", DEFAULT_NETBIOS_NAME),
    ("WORKGROUP", "WORKGROUP"),
    ("WSD_ENABLED", "1"),
    ("NETBIOS_ENABLED", "0"),
    ("DEVICE_NAME_SYNC", "0"),
    ("AUTH_MODE", "guest"),
    ("SMB_USERNAME", "speedbackup"),
];

fn default_shares() -> Vec<Share> {
    vec![Share {
        name: DEFAULT_SHARE_NAME.into(),
        path: DEFAULT_SHARE_PATH.into(),
        read_only: false,
        enabled: true,
    }]
}

fn is_global_key(key: &str) -> bool {
    DEFAULTS.iter().any(|(name, _)| *name == key)
}

fn is_legacy_share_key(key: &str) -> bool {
    matches!(key, "SHARE_NAME" | "SHARE_PATH" | "READ_ONLY")
}

/// Numbered share keys are SHARE_<index>_NAME|PATH|READ_ONLY|ENABLED.
fn share_key(key: &str) -> Option<(usize, &'static str)> {
    let rest = key.strip_prefix("SHARE_")?;
    let (index, field) = rest.split_once('_')?;
    if index.is_empty()
        || !index.bytes().all(|b| b.is_ascii_digit())
        || (index.len() > 1 && index.starts_with('0'))
    {
        return None;
    }
    let index = index.parse::<usize>().ok()?;
    let field = match field {
        "NAME" => "NAME",
        "PATH" => "PATH",
        "READ_ONLY" => "READ_ONLY",
        "ENABLED" => "ENABLED",
        _ => return None,
    };
    Some((index, field))
}

fn is_input_key(key: &str) -> bool {
    is_global_key(key)
        || key == "MT_COMPAT_MODE"
        || key == "SHARE_COUNT"
        || is_legacy_share_key(key)
        || share_key(key).is_some()
}

pub fn shares(c: &Config) -> Result<Vec<Share>> {
    let count = c
        .get("SHARE_COUNT")
        .ok_or("缺少 SHARE_COUNT")?
        .parse::<usize>()
        .map_err(|_| "SHARE_COUNT 必须是数字")?;
    if !(1..=MAX_SHARES).contains(&count) {
        return Err(format!("共享数量必须在 1～{MAX_SHARES} 之间").into());
    }
    let mut out = Vec::with_capacity(count);
    for i in 1..=count {
        let name = c
            .get(&format!("SHARE_{i}_NAME"))
            .ok_or_else(|| format!("缺少 SHARE_{i}_NAME"))?
            .clone();
        let path = c
            .get(&format!("SHARE_{i}_PATH"))
            .ok_or_else(|| format!("缺少 SHARE_{i}_PATH"))?
            .clone();
        let read_only = match c
            .get(&format!("SHARE_{i}_READ_ONLY"))
            .ok_or_else(|| format!("缺少 SHARE_{i}_READ_ONLY"))?
            .as_str()
        {
            "0" => false,
            "1" => true,
            _ => return Err(format!("SHARE_{i}_READ_ONLY 必须是 0 或 1").into()),
        };
        let enabled = match c
            .get(&format!("SHARE_{i}_ENABLED"))
            .map(String::as_str)
        {
            None | Some("1") => true,
            Some("0") => false,
            Some(_) => return Err(format!("SHARE_{i}_ENABLED 必须是 0 或 1").into()),
        };
        out.push(Share {
            name,
            path,
            read_only,
            enabled,
        });
    }
    Ok(out)
}

fn write_shares(c: &mut Config, list: &[Share]) -> Result<()> {
    if list.is_empty() || list.len() > MAX_SHARES {
        return Err(format!("共享数量必须在 1～{MAX_SHARES} 之间").into());
    }
    c.retain(|key, _| key != "SHARE_COUNT" && share_key(key).is_none());
    c.insert("SHARE_COUNT".into(), list.len().to_string());
    for (i, share) in list.iter().enumerate() {
        let n = i + 1;
        c.insert(format!("SHARE_{n}_NAME"), share.name.clone());
        c.insert(format!("SHARE_{n}_PATH"), share.path.clone());
        c.insert(
            format!("SHARE_{n}_READ_ONLY"),
            if share.read_only { "1" } else { "0" }.into(),
        );
        c.insert(
            format!("SHARE_{n}_ENABLED"),
            if share.enabled { "1" } else { "0" }.into(),
        );
    }
    Ok(())
}

pub fn parse(s: &str) -> Result<Config> {
    if s.len() > 65536 {
        return Err("配置超过 64 KiB".into());
    }
    let mut raw: BTreeMap<String, String> = BTreeMap::new();
    for line in s.lines() {
        let line = line.trim_end_matches('\r');
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue;
        }
        let (k, v) = line.split_once('=').ok_or("配置行格式无效")?;
        if !is_input_key(k) {
            return Err(format!("未知配置项：{k}").into());
        }
        raw.insert(k.into(), v.into());
    }

    let mut c: Config = DEFAULTS
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    for (k, v) in &raw {
        if is_global_key(k) || k == "MT_COMPAT_MODE" {
            c.insert(k.clone(), v.clone());
        }
    }

    let has_numbered = raw.contains_key("SHARE_COUNT") || raw.keys().any(|k| share_key(k).is_some());
    let has_legacy = raw.keys().any(|k| is_legacy_share_key(k));
    if has_numbered && has_legacy {
        return Err("旧单共享字段不能与新的多共享字段混用".into());
    }

    let list = if has_numbered {
        if !raw.contains_key("SHARE_COUNT") {
            return Err("缺少 SHARE_COUNT".into());
        }
        let count = raw["SHARE_COUNT"]
            .parse::<usize>()
            .map_err(|_| "SHARE_COUNT 必须是数字")?;
        if !(1..=MAX_SHARES).contains(&count) {
            return Err(format!("共享数量必须在 1～{MAX_SHARES} 之间").into());
        }
        let mut share_map: BTreeMap<String, String> = BTreeMap::new();
        for (k, v) in &raw {
            if k == "SHARE_COUNT" || share_key(k).is_some() {
                share_map.insert(k.clone(), v.clone());
            }
        }
        if raw
            .keys()
            .filter_map(|k| share_key(k))
            .any(|(index, _)| index > count)
        {
            return Err("存在编号超出 SHARE_COUNT 的共享配置".into());
        }
        shares(&share_map)?
    } else if has_legacy {
        vec![Share {
            name: raw
                .get("SHARE_NAME")
                .cloned()
                .unwrap_or_else(|| DEFAULT_SHARE_NAME.into()),
            path: raw
                .get("SHARE_PATH")
                .cloned()
                .unwrap_or_else(|| DEFAULT_SHARE_PATH.into()),
            read_only: match raw.get("READ_ONLY").map(String::as_str) {
                None | Some("0") => false,
                Some("1") => true,
                Some(_) => return Err("READ_ONLY 必须是 0 或 1".into()),
            },
            enabled: true,
        }]
    } else {
        default_shares()
    };

    write_shares(&mut c, &list)?;
    validate(&c)?;
    Ok(c)
}

pub fn load(p: &Path) -> Result<Config> {
    match fs::read_to_string(p) {
        Ok(s) => {
            // Older WebUI releases offered a dialect absent from Samba 4.25.1.
            // Recover persisted settings only; new updates still reject it.
            let recovered = s
                .lines()
                .map(|line| match line.trim_end_matches('\r') {
                    "MIN_PROTOCOL=SMB3_10" => "MIN_PROTOCOL=SMB3_11",
                    "MAX_PROTOCOL=SMB3_10" => "MAX_PROTOCOL=SMB3_11",
                    _ => line,
                })
                .collect::<Vec<_>>()
                .join("\n");
            parse(&recovered)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => parse(""),
        Err(e) => Err(e.into()),
    }
}

pub fn validate(c: &Config) -> Result<()> {
    for key in c.keys() {
        if !is_global_key(key)
            && key != "MT_COMPAT_MODE"
            && key != "SHARE_COUNT"
            && share_key(key).is_none()
        {
            return Err(format!("未知配置项：{key}").into());
        }
    }
    if let Some(v) = c.get("MT_COMPAT_MODE") {
        if !matches!(v.as_str(), "0" | "1") {
            return Err("MT_COMPAT_MODE 必须是 0 或 1".into());
        }
    }
    for (k, v) in c {
        if v.len() > 4096 || v.chars().any(char::is_control) {
            return Err(format!("配置值包含非法字符或长度超限：{k}").into());
        }
    }
    for k in [
        "AUTO_START",
        "AUTO_RECONNECT",
        "ENABLED",
        "NOTIFY_ENABLED",
        "BIND_INTERFACES",
        "INTERFACES_AUTO",
        "WSD_ENABLED",
        "NETBIOS_ENABLED",
        "DEVICE_NAME_SYNC",
    ] {
        if !matches!(c[k].as_str(), "0" | "1") {
            return Err(format!("{k} 必须是 0 或 1").into());
        }
    }
    if c["PORT"].parse::<u16>().unwrap_or(0) == 0 {
        return Err("端口必须在 1～65535 之间".into());
    }
    if c["NETBIOS_ENABLED"] == "1" {
        let name = &c["NETBIOS_NAME"];
        let bytes = name.as_bytes();
        if bytes.is_empty()
            || bytes.len() > 15
            || bytes.first() == Some(&b'-')
            || bytes.last() == Some(&b'-')
            || !bytes
                .iter()
                .all(|b| b.is_ascii_alphanumeric() || *b == b'-')
        {
            return Err(
                "启用 NetBIOS 时，设备名称必须是 1～15 位 ASCII 字母、数字或连字符，且不能以连字符开头或结尾"
                    .into(),
            );
        }
    }
    if !matches!(c["AUTH_MODE"].as_str(), "guest" | "user") {
        return Err("认证模式无效".into());
    }
    let username = &c["SMB_USERNAME"];
    if username.is_empty()
        || username.len() > 32
        || !username
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    {
        return Err("SMB 用户名无效".into());
    }

    let list = shares(c)?;
    let count = list.len();
    if c.keys()
        .filter_map(|k| share_key(k))
        .any(|(index, _)| index > count)
    {
        return Err("存在编号超出 SHARE_COUNT 的共享配置".into());
    }
    let mut names = BTreeSet::new();
    for (i, share) in list.iter().enumerate() {
        let n = i + 1;
        if share.name.is_empty()
            || share.name.len() > 128
            || share.name
                .contains(['[', ']', '/', '\\', ':', '*', '?', '"', '<', '>', '|', '%'])
            || share.name.eq_ignore_ascii_case("global")
        {
            return Err(format!("第 {n} 个共享的名称无效").into());
        }
        if !share.path.starts_with('/')
            || share.path.contains('%')
            || Path::new(&share.path)
                .components()
                .any(|component| matches!(component, std::path::Component::ParentDir))
        {
            return Err(format!("第 {n} 个共享的路径无效").into());
        }
        if !names.insert(share.name.to_lowercase()) {
            return Err(format!("共享名称重复：{}", share.name).into());
        }
    }

    let protocols = [
        "NT1", "SMB2", "SMB2_02", "SMB2_10", "SMB3", "SMB3_00", "SMB3_02", "SMB3_11",
    ];
    for k in ["MIN_PROTOCOL", "MAX_PROTOCOL"] {
        if !protocols.contains(&c[k].as_str()) {
            return Err("SMB 协议无效".into());
        }
    }
    let rank = |s: &str| match s {
        "NT1" => 0,
        "SMB2_02" => 1,
        "SMB2" | "SMB2_10" => 2,
        "SMB3_00" => 3,
        "SMB3_02" => 4,
        _ => 6,
    };
    if rank(&c["MIN_PROTOCOL"]) > rank(&c["MAX_PROTOCOL"]) {
        return Err("最低 SMB 协议不能高于最高 SMB 协议".into());
    }
    Ok(())
}

fn normalize_share_keys(c: &mut Config) -> Result<()> {
    let count = c
        .get("SHARE_COUNT")
        .ok_or("缺少 SHARE_COUNT")?
        .parse::<usize>()
        .map_err(|_| "SHARE_COUNT 必须是数字")?;
    if !(1..=MAX_SHARES).contains(&count) {
        return Err(format!("共享数量必须在 1～{MAX_SHARES} 之间").into());
    }
    c.retain(|key, _| share_key(key).is_none_or(|(index, _)| index <= count));
    Ok(())
}

pub fn update(c: &mut Config, args: &[String]) -> Result<()> {
    for arg in args {
        let (k, v) = arg.split_once('=').ok_or("参数格式应为 KEY=value")?;
        if k == "SHARE_COUNT" {
            let count = v.parse::<usize>().map_err(|_| "SHARE_COUNT 必须是数字")?;
            if !(1..=MAX_SHARES).contains(&count) {
                return Err(format!("共享数量必须在 1～{MAX_SHARES} 之间").into());
            }
            c.insert(k.into(), v.into());
        } else if let Some((index, field)) = share_key(k) {
            if index == 0 || index > MAX_SHARES {
                return Err("共享编号无效".into());
            }
            if matches!(field, "READ_ONLY" | "ENABLED") && !matches!(v, "0" | "1") {
                return Err(format!("{k} 必须是 0 或 1").into());
            }
            c.insert(k.into(), v.into());
        } else if is_legacy_share_key(k) {
            let field = match k {
                "SHARE_NAME" => "NAME",
                "SHARE_PATH" => "PATH",
                "READ_ONLY" => "READ_ONLY",
                _ => unreachable!(),
            };
            if field == "READ_ONLY" && !matches!(v, "0" | "1") {
                return Err("READ_ONLY 必须是 0 或 1".into());
            }
            c.insert(format!("SHARE_1_{field}"), v.into());
        } else if is_global_key(k) || k == "MT_COMPAT_MODE" {
            c.insert(k.into(), v.into());
        } else {
            return Err(format!("未知配置项：{k}").into());
        }
    }
    normalize_share_keys(c)?;
    validate(c)
}

/// Read-only compatibility view for get_config; never used for saving.
pub fn with_legacy_aliases(c: &Config) -> Result<Config> {
    let mut out = c.clone();
    if let Some(first) = shares(c)?.first() {
        out.insert("SHARE_NAME".into(), first.name.clone());
        out.insert("SHARE_PATH".into(), first.path.clone());
        out.insert(
            "READ_ONLY".into(),
            if first.read_only { "1" } else { "0" }.into(),
        );
    }
    Ok(out)
}

pub fn atomic(p: &Path, bytes: &[u8], mode: u32) -> Result<()> {
    let parent = p.parent().ok_or("缺少父目录")?;
    fs::create_dir_all(parent)?;
    let tmp = parent.join(format!(
        ".smbctl-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos()
    ));
    let result = (|| -> Result<()> {
        let mut f = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(mode)
            .open(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        fs::rename(&tmp, p)?;
        fs::File::open(parent)?.sync_all()?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

pub fn save(p: &Path, c: &Config) -> Result<()> {
    validate(c)?;
    let list = shares(c)?;
    let mut s = DEFAULTS
        .iter()
        .map(|(k, _)| format!("{k}={}\n", c[*k]))
        .collect::<String>();
    s.push_str(&format!("SHARE_COUNT={}\n", list.len()));
    for (i, share) in list.iter().enumerate() {
        let n = i + 1;
        s.push_str(&format!("SHARE_{n}_NAME={}\n", share.name));
        s.push_str(&format!("SHARE_{n}_PATH={}\n", share.path));
        s.push_str(&format!(
            "SHARE_{n}_READ_ONLY={}\n",
            if share.read_only { "1" } else { "0" }
        ));
        s.push_str(&format!(
            "SHARE_{n}_ENABLED={}\n",
            if share.enabled { "1" } else { "0" }
        ));
    }
    if let Some(v) = c.get("MT_COMPAT_MODE") {
        s.push_str(&format!("MT_COMPAT_MODE={v}\n"));
    }
    if fs::read(p).ok().as_deref() == Some(s.as_bytes()) {
        return Ok(());
    }
    atomic(p, s.as_bytes(), 0o600)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_share_is_internal_storage() {
        let c = parse("").unwrap();
        assert_eq!(
            shares(&c).unwrap(),
            vec![Share {
                name: DEFAULT_SHARE_NAME.into(),
                path: DEFAULT_SHARE_PATH.into(),
                read_only: false,
                enabled: true
            }]
        );
    }

    #[test]
    fn share_enabled_defaults_true_and_can_be_saved_disabled() {
        let c = parse(
            "SHARE_COUNT=2\n\
             SHARE_1_NAME=InternalStorage\n\
             SHARE_1_PATH=/storage/emulated/0\n\
             SHARE_1_READ_ONLY=0\n\
             SHARE_2_NAME=Root\n\
             SHARE_2_PATH=/\n\
             SHARE_2_READ_ONLY=1\n\
             SHARE_2_ENABLED=0\n",
        )
        .unwrap();
        let list = shares(&c).unwrap();
        assert!(list[0].enabled);
        assert!(!list[1].enabled);
        assert!(list[1].read_only);
        let mut updated = c.clone();
        update(&mut updated, &["SHARE_2_ENABLED=1".into()]).unwrap();
        assert!(shares(&updated).unwrap()[1].enabled);
        assert!(parse(
            "SHARE_COUNT=1\n\
             SHARE_1_NAME=Test\n\
             SHARE_1_PATH=/storage/emulated/0\n\
             SHARE_1_READ_ONLY=0\n\
             SHARE_1_ENABLED=yes\n"
        )
        .is_err());
        let mut legacy = parse("SHARE_NAME=Legacy\nSHARE_PATH=/sdcard/Legacy\n").unwrap();
        assert!(shares(&legacy).unwrap()[0].enabled);
        update(&mut legacy, &["SHARE_1_ENABLED=0".into()]).unwrap();
        assert!(!shares(&legacy).unwrap()[0].enabled);
    }

    #[test]
    fn notification_switch_defaults_off_and_validates() {
        let c = parse("").unwrap();
        assert_eq!(c["NOTIFY_ENABLED"], "0");
        let c = parse("NOTIFY_ENABLED=1\n").unwrap();
        assert_eq!(c["NOTIFY_ENABLED"], "1");
        assert!(parse("NOTIFY_ENABLED=2\n").is_err());
    }

    #[test]
    fn auto_reconnect_switch_defaults_off_and_validates() {
        let c = parse("").unwrap();
        assert_eq!(c["AUTO_RECONNECT"], "0");
        assert_eq!(parse("AUTO_RECONNECT=1\n").unwrap()["AUTO_RECONNECT"], "1");
        assert!(parse("AUTO_RECONNECT=yes\n").is_err());
    }

    #[test]
    fn netbios_switch_defaults_off_and_validates_name() {
        let c = parse("").unwrap();
        assert_eq!(c["NETBIOS_ENABLED"], "0");
        assert!(parse("NETBIOS_ENABLED=1\nNETBIOS_NAME=Phone-1\n").is_ok());
        assert!(parse("NETBIOS_ENABLED=1\nNETBIOS_NAME=SixteenCharsName\n").is_err());
        assert!(parse("NETBIOS_ENABLED=1\nNETBIOS_NAME=-bad\n").is_err());
        assert!(parse("NETBIOS_ENABLED=2\n").is_err());
    }

    #[test]
    fn legacy_config_migrates_single_share() {
        let c = parse("SHARE_NAME=Legacy\nSHARE_PATH=/sdcard/Legacy\nREAD_ONLY=1\n").unwrap();
        let list = shares(&c).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, "Legacy");
        assert_eq!(list[0].path, "/sdcard/Legacy");
        assert!(list[0].read_only);
        let aliases = with_legacy_aliases(&c).unwrap();
        assert_eq!(aliases["SHARE_PATH"], "/sdcard/Legacy");
        assert_eq!(aliases["READ_ONLY"], "1");
    }

    #[test]
    fn multiple_shares_and_duplicate_names() {
        let c = parse(
            "SHARE_COUNT=2\n\
             SHARE_1_NAME=InternalStorage\n\
             SHARE_1_PATH=/storage/emulated/0\n\
             SHARE_1_READ_ONLY=0\n\
             SHARE_2_NAME=Music\n\
             SHARE_2_PATH=/storage/emulated/0/Music\n\
             SHARE_2_READ_ONLY=1\n",
        )
        .unwrap();
        let list = shares(&c).unwrap();
        assert_eq!(list.len(), 2);
        assert!(list[1].read_only);
        assert!(parse(
            "SHARE_COUNT=2\n\
             SHARE_1_NAME=InternalStorage\nSHARE_1_PATH=/storage/emulated/0\nSHARE_1_READ_ONLY=0\n\
             SHARE_2_NAME=internalstorage\nSHARE_2_PATH=/storage/emulated/0/Music\nSHARE_2_READ_ONLY=1\n"
        )
        .is_err());
    }

    #[test]
    fn legacy_metadata_is_preserved_without_changing_settings() {
        let baseline = parse(
            "AUTH_MODE=user\n\
             SHARE_COUNT=1\n\
             SHARE_1_NAME=InternalStorage\n\
             SHARE_1_PATH=/storage/emulated/0\n\
             SHARE_1_READ_ONLY=0\n",
        )
        .unwrap();
        let dir = std::path::PathBuf::from(format!(
            "/data/local/tmp/smbctl-legacy-{}",
            std::process::id()
        ));
        let p = dir.join("config.conf");
        for value in ["0", "1"] {
            let mut c = parse(&format!(
                "AUTH_MODE=user\nSHARE_PATH=/storage/emulated/0\nMT_COMPAT_MODE={value}\n"
            ))
            .unwrap();
            save(&p, &c).unwrap();
            assert_eq!(load(&p).unwrap(), c);
            assert_eq!(c.remove("MT_COMPAT_MODE").unwrap(), value);
            assert_eq!(c, baseline);
        }
        assert!(parse("MT_COMPAT_MODE=$(touch evil)").is_err());
        assert!(parse("UNKNOWN_SETTING=0").is_err());
        std::fs::remove_file(p).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn literal_paths() {
        let c = parse(
            "SHARE_COUNT=1\n\
             SHARE_1_NAME=Test\n\
             SHARE_1_PATH=/data/Music $(touch evil) '中文 音乐'\n\
             SHARE_1_READ_ONLY=0\n",
        )
        .unwrap();
        assert_eq!(
            shares(&c).unwrap()[0].path,
            "/data/Music $(touch evil) '中文 音乐'"
        );
    }

    #[test]
    fn unsupported_dialects_are_rejected() {
        for value in ["SMB3_10", "SMB2_22", "SMB2_24", "SMB4", "3.1.1"] {
            for key in ["MIN_PROTOCOL", "MAX_PROTOCOL"] {
                assert!(parse(&format!("{key}={value}\n")).is_err());
            }
        }
        assert!(parse("MIN_PROTOCOL=SMB3_11\nMAX_PROTOCOL=SMB3_11\n").is_ok());
        let path = std::env::temp_dir().join(format!("smb-protocol-{}", std::process::id()));
        std::fs::write(&path, "MIN_PROTOCOL=SMB3_10\nMAX_PROTOCOL=SMB3_11\n").unwrap();
        let config = load(&path).unwrap();
        assert_eq!(config["MIN_PROTOCOL"], "SMB3_11");
        assert_eq!(config["MAX_PROTOCOL"], "SMB3_11");
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn protocol_aliases_obey_samba_order() {
        for (min, max) in [
            ("SMB3", "NT1"),
            ("SMB3", "SMB2"),
            ("SMB2", "SMB2_02"),
            ("SMB3_11", "SMB2"),
        ] {
            assert!(parse(&format!("MIN_PROTOCOL={min}\nMAX_PROTOCOL={max}\n")).is_err());
        }
        for (min, max) in [
            ("SMB2_02", "SMB2"),
            ("SMB2", "SMB2_10"),
            ("SMB3_11", "SMB3"),
        ] {
            assert!(parse(&format!("MIN_PROTOCOL={min}\nMAX_PROTOCOL={max}\n")).is_ok());
        }
    }

    #[test]
    fn rejects_injection() {
        let base = "SHARE_COUNT=1\nSHARE_1_NAME=Test\nSHARE_1_PATH=/data\nSHARE_1_READ_ONLY=0\n";
        for s in [
            "PORT=0",
            "PORT=65536",
            "AUTO_START=yes",
            "NOTIFY_ENABLED=yes",
            "EXTRA_INTERFACES=x\ty",
            "AUTH_MODE=other",
            "SHARE_1_NAME=x]\n[evil",
            "SHARE_1_PATH=/data/../etc",
            "SHARE_1_READ_ONLY=yes",
            "SHARE_COUNT=0",
            "SHARE_COUNT=2",
        ] {
            assert!(parse(&format!("{base}{s}\n")).is_err(), "{s}");
        }
        assert!(parse("SHARE_PATH=/data/../etc\n").is_err());
    }

    #[test]
    fn update_legacy_alias_and_remove_extra_share() {
        let mut c = parse(
            "SHARE_COUNT=2\n\
             SHARE_1_NAME=InternalStorage\nSHARE_1_PATH=/storage/emulated/0\nSHARE_1_READ_ONLY=0\n\
             SHARE_2_NAME=Music\nSHARE_2_PATH=/storage/emulated/0/Music\nSHARE_2_READ_ONLY=1\n",
        )
        .unwrap();
        update(
            &mut c,
            &[
                "SHARE_PATH=/sdcard".into(),
                "SHARE_2_NAME=Downloads".into(),
            ],
        )
        .unwrap();
        let list = shares(&c).unwrap();
        assert_eq!(list[0].path, "/sdcard");
        assert_eq!(list[1].name, "Downloads");
        update(&mut c, &["SHARE_COUNT=1".into()]).unwrap();
        assert_eq!(shares(&c).unwrap().len(), 1);
        assert!(!c.contains_key("SHARE_2_NAME"));
    }

    #[test]
    fn atomic_roundtrip_and_validation() {
        let dir = std::path::PathBuf::from(format!(
            "/data/local/tmp/smbctl-unit-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("config.conf");
        let c = parse(
            "SHARE_COUNT=1\n\
             SHARE_1_NAME=Test\n\
             SHARE_1_PATH=/data/中文 音乐 $HOME\n\
             SHARE_1_READ_ONLY=0\n",
        )
        .unwrap();
        save(&p, &c).unwrap();
        assert_eq!(load(&p).unwrap(), c);
        let before = std::fs::read(&p).unwrap();
        let mut bad = c.clone();
        bad.insert("PORT".into(), "0".into());
        assert!(save(&p, &bad).is_err());
        assert_eq!(std::fs::read(&p).unwrap(), before);
        std::fs::remove_file(p).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
}
