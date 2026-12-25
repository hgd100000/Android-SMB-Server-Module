use crate::{config, os, App, Result};
use std::{collections::BTreeSet, fs, process::Command};

impl App {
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
    pub(crate) fn status(&self) -> Result<serde_json::Value> {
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
    pub(crate) fn card(&self) -> Result<()> {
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
}
