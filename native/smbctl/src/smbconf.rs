use crate::{config, config::Config, os, App, Result};
use std::fs;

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

impl App {
    pub(crate) fn usermap(&self, c: &Config) -> Result<()> {
        config::atomic(
            &self.rt.join("private/username.map"),
            format!("!root = {}\n", c["SMB_USERNAME"]).as_bytes(),
            0o600,
        )
    }
    pub(crate) fn conf(&self, c: &Config) -> Result<()> {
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
}
