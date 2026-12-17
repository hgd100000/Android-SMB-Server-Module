(function() {
    let It = null, rr = 0;
    const scriptTool = "/data/adb/modules/smbdwebui/control.sh";

    if (typeof ksu < "u" && typeof ksu.exec == "function") { It = ksu; }
    else if (typeof ap < "u" && typeof ap.exec == "function") { It = ap; }

    const I18N={
      "zh-Hant":{detecting:"檢測中...",running:"執行中",stopped:"已停止",btnStart:"啟動服務",btnStop:"停止 SMB 服務",btnRestart:"重啟 SMB 服務",tabStatus:"目前狀態",tabSettings:"基本設定",tabLogs:"查看日誌",tabTools:"維護中心",statusTitle:"SMB 分享狀態",sharePath:"分享路徑",shareName:"分享名稱",address:"連線位址",access:"讀寫權限",protocol:"SMB 協議",interfaces:"綁定介面",authMode:"認證模式",guestMode:"Guest / 匿名",appearanceTitle:"外觀",themeTitle:"主題",themeAuto:"跟隨系統",themeLight:"白色",themeDark:"黑色",themeOled:"OLED 黑",languageTitle:"語言",shareSettings:"分享設定",readOnly:"唯讀分享",readOnlyDesc:"開啟後客戶端只能讀取，不能寫入或刪除。",autoStart:"開機自動啟動",autoStartDesc:"開機後等待可信任區域網路與儲存解鎖，條件滿足後自動啟動 smbd。",protocolInterface:"協議與介面",minProtocol:"最低 SMB 協議",maxProtocol:"最高 SMB 協議",autoInterfaces:"自動加入目前 IPv4",autoInterfacesDesc:"自動偵測 Wi‑Fi / 行動網路 IP 並加入 interfaces。",bindInterfaces:"只綁定指定介面",bindInterfacesDesc:"通常建議開啟；若連線異常可關閉。",extraInterfaces:"額外 interfaces / CIDR",guestWarning:"Guest 模式無密碼，僅適用於完全可信的私人區域網路；公共網路請使用帳號密碼模式。",save:"保存設定",saveRestart:"保存並重啟",logsConf:"日誌 / 設定檔",readLog:"讀取日誌",viewConf:"查看 smb.conf",waiting:"等待操作...",toolsTitle:"維護中心",textStatus:"文字狀態",refreshCard:"刷新模組卡片",forceStop:"停止全部相關服務",forceStopDesc:"停止 smbd、RPC、WSD 探索與監聽器，並釋放 Wi‑Fi 多播鎖；不影響其他應用程式。",cacheHint:"若模組卡片沒有立刻更新，返回模組列表再進入通常會刷新。",readWrite:"可讀寫",readOnlyValue:"唯讀",starting:"正在啟動...",stopping:"正在停止...",restarting:"正在重啟...",saving:"保存配置...",saveRestarting:"保存並重啟...",reading:"讀取中...",cardRefreshed:"模組卡片已刷新",parseStatusFail:"狀態解析失敗：",parseConfigFail:"設定解析失敗：",initFail:"WebUI 初始化失敗：",liveApplyTitle:"即時套用",liveApplyDesc:"所有設定會自動保存；服務執行中時，必要設定會自動重啟套用。",applying:"正在套用...",applied:"設定已套用",appliedRestarted:"設定已套用並重啟服務",applyFailed:"設定套用失敗",authPasswordRequired:"已切換帳號密碼模式，請設定密碼；完成後服務會自動啟動",authSettings:"認證設定",authGuest:"Guest / 匿名",authUser:"使用者名稱 / 密碼",username:"SMB 使用者名稱",usernameHint:"僅限英數字、點、底線與連字號，最長 32 字元。",password:"SMB 密碼",passwordPlaceholder:"輸入新密碼後離開欄位即時套用",passwordSet:"已設定（••••••••）",passwordStatusLabel:"密碼狀態",passwordMaskHint:"已設定時顯示固定遮罩；模組只保存 NT 雜湊，無法讀回原始密碼。",passwordNotSet:"尚未設定密碼",passwordEmpty:"密碼不能為空",passwordApplying:"正在設定密碼...",passwordApplied:"密碼已設定",passwordFailed:"密碼設定失敗",authHint:"帳密模式會停用 Guest，適合其他手機或 Windows 連線；密碼只保存 NT 雜湊，不寫入 config.conf。",protocolHint:"帳密模式建議使用 SMB2_02～SMB3_11；若舊客戶端不相容，可降低最高協議。"},
      "zh-Hans":{detecting:"检测中...",running:"运行中",stopped:"已停止",btnStart:"启动服务",btnStop:"停止 SMB 服务",btnRestart:"重启 SMB 服务",tabStatus:"当前状态",tabSettings:"基本设置",tabLogs:"查看日志",tabTools:"维护中心",statusTitle:"SMB 共享状态",sharePath:"共享路径",shareName:"共享名称",address:"连接地址",access:"读写权限",protocol:"SMB 协议",interfaces:"绑定接口",authMode:"认证模式",guestMode:"Guest / 匿名",appearanceTitle:"外观",themeTitle:"主题",themeAuto:"跟随系统",themeLight:"浅色",themeDark:"深色",themeOled:"OLED 黑",languageTitle:"语言",shareSettings:"共享设置",readOnly:"只读共享",readOnlyDesc:"开启后客户端只能读取，不能写入或删除。",autoStart:"开机自动启动",autoStartDesc:"开机后等待可信任局域网与存储解锁，条件满足后自动启动 smbd。",protocolInterface:"协议与接口",minProtocol:"最低 SMB 协议",maxProtocol:"最高 SMB 协议",autoInterfaces:"自动加入当前 IPv4",autoInterfacesDesc:"自动检测 Wi‑Fi / 移动网络 IP 并加入 interfaces。",bindInterfaces:"只绑定指定接口",bindInterfacesDesc:"通常建议开启；如果连接异常可以关闭。",extraInterfaces:"额外 interfaces / CIDR",guestWarning:"Guest 模式无密码，仅适用于完全可信的私人局域网；公共网络请使用账号密码模式。",save:"保存设置",saveRestart:"保存并重启",logsConf:"日志 / 配置文件",readLog:"读取日志",viewConf:"查看 smb.conf",waiting:"等待操作...",toolsTitle:"维护中心",textStatus:"文字状态",refreshCard:"刷新模块卡片",forceStop:"停止全部相关服务",forceStopDesc:"停止 smbd、RPC、WSD 发现与监听器，并释放 Wi‑Fi 多播锁；不影响其他应用。",cacheHint:"如果模块卡片没有立刻更新，返回模块列表再进入通常会刷新。",readWrite:"可读写",readOnlyValue:"只读",starting:"正在启动...",stopping:"正在停止...",restarting:"正在重启...",saving:"保存配置...",saveRestarting:"保存并重启...",reading:"读取中...",cardRefreshed:"模块卡片已刷新",parseStatusFail:"状态解析失败：",parseConfigFail:"设置解析失败：",initFail:"WebUI 初始化失败：",liveApplyTitle:"即时应用",liveApplyDesc:"所有设置会自动保存；服务运行中时，必要设置会自动重启应用。",applying:"正在应用...",applied:"设置已应用",appliedRestarted:"设置已应用并重启服务",applyFailed:"设置应用失败",authPasswordRequired:"已切换账号密码模式，请设置密码；完成后服务会自动启动",authSettings:"认证设置",authGuest:"Guest / 匿名",authUser:"用户名 / 密码",username:"SMB 用户名",usernameHint:"仅限字母、数字、点、下划线和连字符，最长 32 个字符。",password:"SMB 密码",passwordPlaceholder:"输入新密码后离开输入框立即应用",passwordSet:"已设置（••••••••）",passwordStatusLabel:"密码状态",passwordMaskHint:"已设置时显示固定遮罩；模块只保存 NT 哈希，无法读回原始密码。",passwordNotSet:"尚未设置密码",passwordEmpty:"密码不能为空",passwordApplying:"正在设置密码...",passwordApplied:"密码已设置",passwordFailed:"密码设置失败",authHint:"账号密码模式会停用 Guest，适合其他手机或 Windows 连接；密码只保存 NT 哈希，不写入 config.conf。",protocolHint:"账号密码模式建议使用 SMB2_02～SMB3_11；旧客户端不兼容时可降低最高协议。"},
      "en":{detecting:"Checking...",running:"Running",stopped:"Stopped",btnStart:"Start service",btnStop:"Stop SMB service",btnRestart:"Restart SMB service",tabStatus:"Status",tabSettings:"Settings",tabLogs:"Logs",tabTools:"Tools",statusTitle:"SMB share status",sharePath:"Share path",shareName:"Share name",address:"Address",access:"Access",protocol:"SMB protocol",interfaces:"Interfaces",authMode:"Auth mode",guestMode:"Guest / Anonymous",appearanceTitle:"Appearance",themeTitle:"Theme",themeAuto:"System",themeLight:"Light",themeDark:"Dark",themeOled:"OLED Black",languageTitle:"Language",shareSettings:"Share settings",readOnly:"Read-only share",readOnlyDesc:"Clients can read only; writing and deletion are disabled.",autoStart:"Start on boot",autoStartDesc:"At boot, wait for a trusted LAN and storage unlock, then start smbd automatically.",protocolInterface:"Protocol and interfaces",minProtocol:"Minimum SMB protocol",maxProtocol:"Maximum SMB protocol",autoInterfaces:"Auto-add current IPv4",autoInterfacesDesc:"Detect Wi‑Fi / mobile IPv4 addresses and add them to interfaces.",bindInterfaces:"Bind only listed interfaces",bindInterfacesDesc:"Usually recommended; disable it if clients cannot connect.",extraInterfaces:"Extra interfaces / CIDR",guestWarning:"Guest mode has no password and is only for fully trusted private LANs; use username/password mode on public networks.",save:"Save settings",saveRestart:"Save and restart",logsConf:"Logs / config",readLog:"Read log",viewConf:"View smb.conf",waiting:"Waiting...",toolsTitle:"Maintenance",textStatus:"Text status",refreshCard:"Refresh module card",forceStop:"Stop all related services",forceStopDesc:"Stops smbd, RPC, WSD discovery and the watcher, and releases the Wi‑Fi multicast lock. Other apps are not affected.",cacheHint:"If the module card does not update immediately, leave and re-enter the module list.",readWrite:"Read/write",readOnlyValue:"Read-only",starting:"Starting...",stopping:"Stopping...",restarting:"Restarting...",saving:"Saving...",saveRestarting:"Saving and restarting...",reading:"Reading...",cardRefreshed:"Module card refreshed",parseStatusFail:"Status parse failed: ",parseConfigFail:"Config parse failed: ",initFail:"WebUI initialization failed: ",liveApplyTitle:"Live apply",liveApplyDesc:"All settings are saved automatically. When the service is running, settings that require it are applied by an automatic restart.",applying:"Applying...",applied:"Settings applied",appliedRestarted:"Settings applied and service restarted",applyFailed:"Failed to apply settings",authPasswordRequired:"User/password mode selected. Set a password and the service will start automatically",authSettings:"Authentication",authGuest:"Guest / Anonymous",authUser:"Username / Password",username:"SMB username",usernameHint:"Letters, numbers, dot, underscore and hyphen only; maximum 32 characters.",password:"SMB password",passwordPlaceholder:"Enter a new password, then leave the field to apply",passwordSet:"Set (••••••••)",passwordStatusLabel:"Password status",passwordMaskHint:"A fixed mask is shown when set. Only the NT hash is stored, so the original password cannot be recovered.",passwordNotSet:"Password is not set",passwordEmpty:"Password cannot be empty",passwordApplying:"Setting password...",passwordApplied:"Password set",passwordFailed:"Failed to set password",authHint:"Username/password mode disables Guest access and is recommended for other phones or Windows. Only the NT hash is stored; plaintext is not written to config.conf.",protocolHint:"SMB2_02 through SMB3_11 is recommended for password mode. Lower the maximum protocol for older clients."}
    };
    Object.assign(I18N["zh-Hant"], {
        addShare:"新增分享", removeShare:"刪除", shareLabel:"分享",
        shareEnabled:"啟用分享", shareEnabledDesc:"關閉後保留設定，但不寫入 smb.conf；需要時再開啟。", shareDisabled:"已停用",
        waitingStorage:"等待使用者解鎖／儲存解密",
        waitingNetwork:"等待可信任區域網路",
        waitingNetworkAndStorage:"等待可信任區域網路與儲存解鎖",
        shareInvalid:"請完整填寫分享名稱與路徑，並確認名稱不重複。",
        autoStartDesc:"開機時拉起常駐監聽；執行中關閉只影響下次開機。",
        autoReconnect:"網路恢復自動重連", autoReconnectDesc:"服務執行中斷網時暫停 SMB 並保留低功耗監聽，網路恢復後自動重啟；手動停止會結束監聽。",
        notifySettings:"系統通知", notifyEnabled:"啟用系統通知",
        notifyEnabledDesc:"僅保留一條 SMB Server 通知：執行時顯示運行狀態，等待網路時顯示已暫停，手動停止後更新為已停止。關閉後不再傳送新通知；已顯示的通知需手動滑掉。"
    });
    Object.assign(I18N["zh-Hans"], {
        addShare:"添加共享", removeShare:"删除", shareLabel:"共享",
        shareEnabled:"启用共享", shareEnabledDesc:"关闭后保留配置，但不写入 smb.conf；需要时再开启。", shareDisabled:"已停用",
        waitingStorage:"等待用户解锁／存储解密",
        waitingNetwork:"等待可信任局域网",
        waitingNetworkAndStorage:"等待可信任局域网与存储解锁",
        shareInvalid:"请完整填写共享名称与路径，并确认名称不重复。",
        autoStartDesc:"开机时拉起常驻监听；运行中关闭只影响下次开机。",
        autoReconnect:"网络恢复自动重连", autoReconnectDesc:"服务运行中断网时暂停 SMB 并保留低功耗监听，网络恢复后自动重启；手动停止会结束监听。",
        notifySettings:"系统通知", notifyEnabled:"启用系统通知",
        notifyEnabledDesc:"仅保留一条 SMB Server 通知：运行时显示运行状态，等待网络时显示已暂停，手动停止后更新为已停止。关闭后不再发送新通知；已显示的通知需手动划掉。"
    });
    Object.assign(I18N["en"], {
        addShare:"Add share", removeShare:"Remove", shareLabel:"Share",
        shareEnabled:"Enable share", shareEnabledDesc:"Keeps the configuration but does not write it to smb.conf; turn it on when needed.", shareDisabled:"Disabled",
        waitingStorage:"Waiting for storage unlock/decryption",
        waitingNetwork:"Waiting for a trusted LAN",
        waitingNetworkAndStorage:"Waiting for a trusted LAN and storage unlock",
        shareInvalid:"Enter a unique name and path for every share.",
        autoStartDesc:"Starts the resident watcher at boot; turning it off while running only affects the next boot.",
        autoReconnect:"Reconnect after network recovery", autoReconnectDesc:"Pauses SMB while keeping a low-power watcher when the network drops, then restarts it when the network returns; a manual stop ends the watcher.",
        notifySettings:"System notifications", notifyEnabled:"Enable system notifications",
        notifyEnabledDesc:"Keep a single SMB Server notification: running while active, paused while waiting for network, and stopped after a manual stop. Turning it off stops new notifications; an existing notification must be dismissed manually."
    });
    Object.assign(I18N["zh-Hant"], {
        netbiosName:"WSD 設備名稱",
        wsdDiscovery:"Windows 網路探索（WSD）",
        wsdDiscoveryDesc:"允許 Windows 10/11 在「網路」中發現此裝置；服務停止或關閉開關後停止。",
        netbiosEnabled:"啟用 NetBIOS 名稱服務（nmbd）",
        netbiosEnabledDesc:"提供傳統 NetBIOS 名稱解析，不啟用 SMB1；裝置名稱最多 15 個字元。適合舊版 Windows 或部分 Linux 用戶端。",
        forceStopDesc:"停止 smbd、RPC、WSD / NetBIOS 與監聽器，並釋放 Wi‑Fi 多播鎖；不影響其他應用程式。"
    });
    Object.assign(I18N["zh-Hans"], {
        netbiosName:"WSD 设备名称",
        wsdDiscovery:"Windows 网络发现（WSD）",
        wsdDiscoveryDesc:"允许 Windows 10/11 在“网络”中发现此设备；服务停止或关闭开关后停止。",
        netbiosEnabled:"启用 NetBIOS 名称服务（nmbd）",
        netbiosEnabledDesc:"提供传统 NetBIOS 名称解析，不启用 SMB1；设备名称最多 15 个字符。适合旧版 Windows 或部分 Linux 客户端。",
        forceStopDesc:"停止 smbd、RPC、WSD / NetBIOS 与监听器，并释放 Wi‑Fi 多播锁；不影响其他应用。"
    });
    Object.assign(I18N["en"], {
        netbiosName:"WSD device name",
        wsdDiscovery:"Windows network discovery (WSD)",
        wsdDiscoveryDesc:"Allow Windows 10/11 to discover this device under Network. Discovery stops when the service stops or the switch is off.",
        netbiosEnabled:"Enable NetBIOS name service (nmbd)",
        netbiosEnabledDesc:"Provides legacy NetBIOS name resolution without SMB1; the device name must be 15 characters or fewer. Intended for older Windows or some Linux clients.",
        forceStopDesc:"Stops smbd, RPC, WSD/NetBIOS and the watcher, and releases the Wi‑Fi multicast lock. Other apps are not affected."
    });
    Object.assign(I18N["zh-Hant"], {
        deviceNameSync:"同步系統裝置名稱（DHCP）",
        deviceNameSyncDesc:"開啟後，開機或修改 WSD 名稱時同步系統裝置名稱；預設名稱不修改。修改後請重新開關一次 Wi‑Fi。",
        deviceNameSynced:"裝置名稱已同步，請關閉再開啟一次 Wi‑Fi 讓新名稱生效。",
        deviceNameInvalid:"WSD 裝置名稱只能使用英文字母、數字與連字號，且不能以連字號開頭或結尾；系統裝置名稱未修改。",
        deviceNameSyncFailed:"WSD 名稱已儲存，但同步系統裝置名稱失敗，請查看日誌。"
    });
    Object.assign(I18N["zh-Hans"], {
        deviceNameSync:"同步系统设备名称（DHCP）",
        deviceNameSyncDesc:"开启后，开机或修改 WSD 名称时同步系统设备名称；默认名称不修改。修改后请重新开关一次 Wi‑Fi。",
        deviceNameSynced:"设备名称已同步，请关闭再打开一次 Wi‑Fi 使新名称生效。",
        deviceNameInvalid:"WSD 设备名称只能使用英文字母、数字和连字符，且不能以连字符开头或结尾；系统设备名称未修改。",
        deviceNameSyncFailed:"WSD 名称已保存，但同步系统设备名称失败，请查看日志。"
    });
    Object.assign(I18N["en"], {
        deviceNameSync:"Sync system device name (DHCP)",
        deviceNameSyncDesc:"Sync the system device name at boot and when the WSD name changes. The default name is not applied. Toggle Wi‑Fi after changing it.",
        deviceNameSynced:"Device name synced. Turn Wi‑Fi off and on once for the new name to take effect.",
        deviceNameInvalid:"The WSD device name may contain only ASCII letters, digits, and hyphens, and cannot start or end with a hyphen. The system name was not changed.",
        deviceNameSyncFailed:"The WSD name was saved, but syncing the system device name failed. Check the log."
    });
    let lang=localStorage.getItem("smbdwebui_lang")||"zh-Hans";
    if(!I18N[lang]) lang="zh-Hans";
    let lastStatus=null;
    let shares=[];
    const MAX_SHARES=32;
    function t(k){return (I18N[lang]&&I18N[lang][k])||I18N["zh-Hans"][k]||k;}
    function applyLang(l){
        if(l && I18N[l]){
            lang=l;
            localStorage.setItem("smbdwebui_lang",lang);
        }
        document.documentElement.lang=(lang==="en"?"en":lang);
        document.querySelectorAll("[data-i18n]").forEach(e=>{
            e.textContent=t(e.dataset.i18n);
        });
        document.querySelectorAll("[data-i18n-placeholder]").forEach(e=>{
            e.setAttribute("placeholder", t(e.dataset.i18nPlaceholder));
        });
        const langSelect=document.getElementById("language-select");
        if(langSelect && langSelect.value!==lang) langSelect.value=lang;
        if(lastStatus) renderStatus(lastStatus);
        else if(elements && elements.statusText) elements.statusText.textContent=t("detecting");
        renderSharesEditor();
    }

    function exec(cmd) {
        return new Promise((resolve) => {
            if (!It) { resolve({ e: -1, s: "", err: "No WebUI API" }); return; }
            const cb = "_mc" + rr++;
            window[cb] = (code, out, err) => {
                delete window[cb];
                resolve({ e: code || 0, s: (out || "").replace(/\r/g, ""), err: err || "" });
            };
            try { It.exec(cmd, "{}", cb); }
            catch (e) { resolve({ e: -2, s: "", err: String(e) }); }
        });
    }

    const $ = id => document.getElementById(id);
    const elements = {
        statusText: $('status-text'),
        pidBadge: $('pid-badge'),
        version: $('smb-version'),
        logContent: $('log-content'),
        sharesEditor: $('shares-editor'),
        st: {
            shareCount: $('st-share-count'),
            shares: $('st-shares'),
            protocol: $('st-protocol'),
            interfaces: $('st-interfaces'),
            auth: $('st-auth-mode'),
            usernameRow: $('st-username-row'),
            username: $('st-smb-username'),
            passwordRow: $('st-password-row'),
            password: $('st-password-status')
        },
        fields: {
            AUTO_START: $('conf-AUTO_START'),
            AUTO_RECONNECT: $('conf-AUTO_RECONNECT'),
            NOTIFY_ENABLED: $('conf-NOTIFY_ENABLED'),
            MIN_PROTOCOL: $('conf-MIN_PROTOCOL'),
            MAX_PROTOCOL: $('conf-MAX_PROTOCOL'),
            BIND_INTERFACES: $('conf-BIND_INTERFACES'),
            INTERFACES_AUTO: $('conf-INTERFACES_AUTO'),
            EXTRA_INTERFACES: $('conf-EXTRA_INTERFACES'),
            PORT: $('conf-PORT'),
            NETBIOS_NAME: $('conf-NETBIOS_NAME'),
            WORKGROUP: $('conf-WORKGROUP'),
            WSD_ENABLED: $('conf-WSD_ENABLED'),
            NETBIOS_ENABLED: $('conf-NETBIOS_ENABLED'),
            DEVICE_NAME_SYNC: $('conf-DEVICE_NAME_SYNC'),
            AUTH_MODE: $('conf-AUTH_MODE'),
            SMB_USERNAME: $('conf-SMB_USERNAME')
        }
    };

    function showToast(msg, duration = 3000) {
        const t = document.createElement('div');
        t.className = 'toast';
        t.textContent = msg;
        $('toast-container').appendChild(t);
        setTimeout(() => t.remove(), duration);
    }

    function setTheme(mode) {
        if (!mode || mode === "auto") {
            document.documentElement.removeAttribute("data-theme");
            localStorage.setItem("smbdwebui_theme", "auto");
        } else {
            document.documentElement.setAttribute("data-theme", mode);
            localStorage.setItem("smbdwebui_theme", mode);
        }
        document.querySelectorAll('[data-theme-btn]').forEach(b => {
            b.classList.toggle('btn-primary', b.dataset.themeBtn === (mode || "auto"));
            b.classList.toggle('btn-secondary', b.dataset.themeBtn !== (mode || "auto"));
        });
    }

    setTheme(localStorage.getItem("smbdwebui_theme") || "auto");

    function shQuote(s) {
        s = String(s ?? "");
        return "'" + s.replace(/'/g, "'\\''") + "'";
    }

    function kvArg(k, v) {
        return shQuote(k + "=" + String(v ?? ""));
    }

    function setLog(s) {
        elements.logContent.textContent = s || "";
    }

    function fieldValue(el) {
        return el.type === "checkbox" ? (el.checked ? "1" : "0") : el.value;
    }

    function buildArgs(keys) {
        const args = [];
        const list = keys || Object.keys(elements.fields);
        for (const key of list) {
            if (key === "SHARE_LIST") {
                args.push(buildSharesArgs());
                continue;
            }
            const el = elements.fields[key];
            if (!el) continue;
            args.push(kvArg(key, fieldValue(el)));
        }
        return args.join(" ");
    }

    function sharesAreValid() {
        if (!shares.length) return false;
        const seen = new Set();
        for (const share of shares) {
            const name = String(share.name || "").trim();
            const path = String(share.path || "").trim();
            if (!name || !path || !path.startsWith("/")) return false;
            const key = name.toLowerCase();
            if (seen.has(key)) return false;
            seen.add(key);
        }
        return true;
    }

    function buildSharesArgs() {
        const args = [kvArg("SHARE_COUNT", String(shares.length))];
        shares.forEach((share, index) => {
            const n = index + 1;
            args.push(kvArg(`SHARE_${n}_NAME`, String(share.name || "").trim()));
            args.push(kvArg(`SHARE_${n}_PATH`, String(share.path || "").trim()));
            args.push(kvArg(`SHARE_${n}_READ_ONLY`, share.readOnly ? "1" : "0"));
            args.push(kvArg(`SHARE_${n}_ENABLED`, share.enabled === false ? "0" : "1"));
        });
        return args.join(" ");
    }

    function markSharesChanged() {
        pendingKeys.add("SHARE_LIST");
        scheduleFlush(300);
    }

    function renderSharesEditor() {
        const box = elements.sharesEditor;
        if (!box) return;
        box.textContent = "";
        shares.forEach((share, index) => {
            const n = index + 1;
            const item = document.createElement("div");
            item.className = "share-edit-item";

            const head = document.createElement("div");
            head.className = "share-edit-head";
            const title = document.createElement("div");
            title.className = "setting-title";
            title.textContent = t("shareLabel") + " " + n;
            const remove = document.createElement("button");
            remove.type = "button";
            remove.className = "btn btn-danger";
            remove.textContent = t("removeShare");
            remove.disabled = shares.length <= 1;
            remove.addEventListener("click", () => {
                if (shares.length <= 1) return;
                shares.splice(index, 1);
                renderSharesEditor();
                markSharesChanged();
            });
            head.append(title, remove);

            const nameField = document.createElement("div");
            nameField.className = "field";
            const nameLabel = document.createElement("label");
            nameLabel.textContent = t("shareName");
            const nameInput = document.createElement("input");
            nameInput.className = "input share-name-input";
            nameInput.type = "text";
            nameInput.maxLength = 128;
            nameInput.value = share.name || "";
            nameInput.placeholder = "InternalStorage";
            nameInput.setAttribute("aria-label", t("shareName"));
            nameInput.addEventListener("input", () => {
                share.name = nameInput.value;
                if (pendingKeys.has("SHARE_LIST")) scheduleFlush(500);
            });
            nameInput.addEventListener("change", () => {
                share.name = nameInput.value;
                markSharesChanged();
            });
            nameInput.addEventListener("keydown", event => {
                if (event.key === "Enter") {
                    event.preventDefault();
                    nameInput.blur();
                }
            });
            nameField.append(nameLabel, nameInput);

            const pathField = document.createElement("div");
            pathField.className = "field";
            const pathLabel = document.createElement("label");
            pathLabel.textContent = t("sharePath");
            const pathInput = document.createElement("input");
            pathInput.className = "input share-path-input";
            pathInput.type = "text";
            pathInput.value = share.path || "";
            pathInput.placeholder = "/storage/emulated/0";
            pathInput.setAttribute("aria-label", t("sharePath"));
            pathInput.addEventListener("input", () => {
                share.path = pathInput.value;
                if (pendingKeys.has("SHARE_LIST")) scheduleFlush(500);
            });
            pathInput.addEventListener("change", () => {
                share.path = pathInput.value;
                markSharesChanged();
            });
            pathInput.addEventListener("keydown", event => {
                if (event.key === "Enter") {
                    event.preventDefault();
                    pathInput.blur();
                }
            });
            pathField.append(pathLabel, pathInput);

            const enabledRow = document.createElement("div");
            enabledRow.className = "setting-row";
            const enabledMain = document.createElement("div");
            enabledMain.className = "setting-main";
            const enabledText = document.createElement("div");
            const enabledTitle = document.createElement("div");
            enabledTitle.className = "setting-title";
            enabledTitle.textContent = t("shareEnabled");
            const enabledDesc = document.createElement("div");
            enabledDesc.className = "setting-sub";
            enabledDesc.textContent = t("shareEnabledDesc");
            enabledText.append(enabledTitle, enabledDesc);
            const enabledToggleLabel = document.createElement("label");
            enabledToggleLabel.className = "toggle";
            const enabledCheckbox = document.createElement("input");
            enabledCheckbox.type = "checkbox";
            enabledCheckbox.checked = share.enabled !== false;
            enabledCheckbox.setAttribute("aria-label", t("shareEnabled"));
            enabledCheckbox.addEventListener("change", () => {
                share.enabled = enabledCheckbox.checked;
                markSharesChanged();
            });
            const enabledSlider = document.createElement("span");
            enabledSlider.className = "slider";
            enabledToggleLabel.append(enabledCheckbox, enabledSlider);
            enabledMain.append(enabledText, enabledToggleLabel);
            enabledRow.appendChild(enabledMain);

            const readRow = document.createElement("div");
            readRow.className = "setting-row";
            const readMain = document.createElement("div");
            readMain.className = "setting-main";
            const readText = document.createElement("div");
            const readTitle = document.createElement("div");
            readTitle.className = "setting-title";
            readTitle.textContent = t("readOnly");
            readText.appendChild(readTitle);
            const toggleLabel = document.createElement("label");
            toggleLabel.className = "toggle";
            const checkbox = document.createElement("input");
            checkbox.type = "checkbox";
            checkbox.checked = !!share.readOnly;
            checkbox.setAttribute("aria-label", t("readOnly"));
            checkbox.addEventListener("change", () => {
                share.readOnly = checkbox.checked;
                markSharesChanged();
            });
            const slider = document.createElement("span");
            slider.className = "slider";
            toggleLabel.append(checkbox, slider);
            readMain.append(readText, toggleLabel);
            readRow.appendChild(readMain);

            item.append(head, nameField, pathField, enabledRow, readRow);
            box.appendChild(item);
        });
        const addButton = $('btn-add-share');
        if (addButton) addButton.disabled = shares.length >= MAX_SHARES;
    }

    const restartRequiredKeys = new Set([
        "SHARE_LIST",
        "MIN_PROTOCOL", "MAX_PROTOCOL", "BIND_INTERFACES",
        "INTERFACES_AUTO", "EXTRA_INTERFACES", "PORT",
        "NETBIOS_NAME", "WORKGROUP", "WSD_ENABLED", "NETBIOS_ENABLED", "AUTH_MODE", "SMB_USERNAME"
    ]);

    const pendingKeys = new Set();
    const PASSWORD_MASK = "••••••••";
    let passwordConfigured = false;
    let applyTimer = null;
    let applyQueue = Promise.resolve();
    let applyInProgress = false;
    let statusRefreshInProgress = false;

    function setLiveApplyState(message, type) {
        const el = document.getElementById("live-apply-state");
        if (!el) return;
        el.textContent = message || "";
        el.className = "small" + (type ? (" " + type) : "");
    }

    async function applyFieldsNow(keys) {
        let effectiveKeys = keys;
        if (keys.includes("SHARE_LIST") && !sharesAreValid()) {
            setLiveApplyState(t("shareInvalid"), "warn");
            effectiveKeys = keys.filter(key => key !== "SHARE_LIST");
        }
        if (!effectiveKeys.length) return;

        const running = !!(lastStatus && lastStatus.running);
        const mustRestart = running && effectiveKeys.some(key => restartRequiredKeys.has(key));
        applyInProgress = true;
        setLiveApplyState(t("applying"), "warn");

        try {
            const command = `sh ${scriptTool} ${mustRestart ? "save_restart" : "set_config"} ${buildArgs(effectiveKeys)}`;
            const res = await exec(command);

            if (res.e === 0) {
                const output = res.s || "";
                if (output.includes("AUTH_PASSWORD_REQUIRED")) {
                    setLiveApplyState(t("authPasswordRequired"), "warn");
                    showToast(t("authPasswordRequired"));
                } else if (output.includes("DEVICE_NAME_SYNCED")) {
                    setLiveApplyState(t("deviceNameSynced"), "ok");
                    showToast(t("deviceNameSynced"), 7000);
                } else if (output.includes("DEVICE_NAME_INVALID")) {
                    setLiveApplyState(t("deviceNameInvalid"), "warn");
                    showToast(t("deviceNameInvalid"), 7000);
                } else if (output.includes("DEVICE_NAME_SYNC_FAILED")) {
                    setLiveApplyState(t("deviceNameSyncFailed"), "warn");
                    showToast(t("deviceNameSyncFailed"), 7000);
                } else {
                    setLiveApplyState(mustRestart ? t("appliedRestarted") : t("applied"), "ok");
                    showToast(mustRestart ? t("appliedRestarted") : t("applied"));
                }
                await refreshAll();
            } else {
                setLiveApplyState(t("applyFailed"), "warn");
                setLog((res.s || "") + (res.err ? ("\nERR:\n" + res.err) : ""));
                await refreshConfig();
            }
        } finally {
            applyInProgress = false;
            if (pendingKeys.size) scheduleFlush(250);
        }
    }

    function flushPendingFields() {
        clearTimeout(applyTimer);
        applyTimer = null;

        if (!pendingKeys.size) return applyQueue;

        const keys = Array.from(pendingKeys);
        pendingKeys.clear();

        applyQueue = applyQueue
            .then(() => applyFieldsNow(keys))
            .catch(err => {
                applyInProgress = false;
                setLiveApplyState(t("applyFailed"), "warn");
                setLog(String(err));
            });

        return applyQueue;
    }

    function scheduleFlush(delay) {
        clearTimeout(applyTimer);
        applyTimer = setTimeout(flushPendingFields, delay);
    }

    function queueFieldApply(key, delay) {
        pendingKeys.add(key);
        scheduleFlush(delay);
    }

    function sharesFromStatus(j) {
        if (Array.isArray(j.shares) && j.shares.length) return j.shares;
        return [{
            name: j.shareName,
            path: j.sharePath,
            readOnly: j.readOnly,
            enabled: "1",
            addresses: j.addresses
        }];
    }

    function renderShareStatus(j) {
        const box = elements.st.shares;
        if (!box) return;
        box.textContent = "";
        const list = sharesFromStatus(j);
        if (elements.st.shareCount) elements.st.shareCount.textContent = String(list.length);
        list.forEach(share => {
            const item = document.createElement("div");
            item.className = "share-status-item";
            const enabled = share.enabled !== "0";
            if (!enabled) item.classList.add("disabled");
            const head = document.createElement("div");
            head.className = "share-status-head";
            const name = document.createElement("b");
            name.textContent = share.name || "-";
            const access = document.createElement("span");
            access.className = "small";
            access.textContent = !enabled
                ? t("shareDisabled")
                : (share.readOnly === "1" ? t("readOnlyValue") : t("readWrite"));
            head.append(name, access);
            const path = document.createElement("div");
            path.className = "small mono";
            path.textContent = share.path || "-";
            const addresses = document.createElement("div");
            addresses.className = "small mono";
            addresses.textContent = String(share.addresses || "").split(/\s+/).filter(Boolean).join("\n") || "-";
            item.append(head, path, addresses);
            box.appendChild(item);
        });
    }

    function renderStatus(j) {
        lastStatus=j;
        const isRunning = !!j.running;
        const waitingStorage = !!j.waitingStorage;
        const waitingNetwork = !!j.waitingNetwork;
        document.body.className = isRunning ? "running" : "stopped";
        const waitingText = waitingStorage && waitingNetwork
            ? t("waitingNetworkAndStorage")
            : waitingStorage
                ? t("waitingStorage")
                : waitingNetwork
                    ? t("waitingNetwork")
                    : "";
        elements.statusText.textContent = isRunning ? t("running") : (waitingText || t("stopped"));
        if (isRunning && j.pid) {
            elements.pidBadge.textContent = "PID: " + j.pid;
            elements.pidBadge.classList.remove('hidden');
        } else {
            elements.pidBadge.classList.add('hidden');
        }
        elements.version.textContent = j.version || "...";
        renderShareStatus(j);
        elements.st.protocol.textContent = (j.minProtocol || "-") + " ~ " + (j.maxProtocol || "-") + " / port " + (j.port || "445");
        elements.st.interfaces.textContent = j.interfaces || "-";
        const userMode = j.authMode === "user";
        elements.st.auth.textContent = userMode ? t("authUser") : t("authGuest");
        if (elements.st.usernameRow) elements.st.usernameRow.style.display = userMode ? "" : "none";
        if (elements.st.passwordRow) elements.st.passwordRow.style.display = userMode ? "" : "none";
        if (elements.st.username) elements.st.username.textContent = userMode ? (j.smbUsername || "-") : "-";
        if (elements.st.password) {
            elements.st.password.textContent = userMode
                ? (j.passwordSet ? t("passwordSet") : t("passwordNotSet"))
                : "-";
            elements.st.password.className = j.passwordSet ? "ok" : "warn";
        }
    }

    async function refreshStatus() {
        if (statusRefreshInProgress) return;
        statusRefreshInProgress = true;
        try {
            const res = await exec(`sh ${scriptTool} status`);
            if (res.e !== 0) throw new Error(res.err || res.s || t("parseStatusFail"));
            const j = JSON.parse(res.s);
            if (typeof j.running !== "boolean") throw new Error(t("parseStatusFail"));
            renderStatus(j);
        } catch (e) {
            setLog(t("parseStatusFail") + "\n" + String(e));
        } finally { statusRefreshInProgress = false; }
    }

    async function refreshConfig() {
        const res = await exec(`sh ${scriptTool} get_config`);
        let conf = {};
        try { conf = JSON.parse(res.s || "{}"); }
        catch (e) { setLog(t("parseConfigFail") + "\n" + res.s + "\n" + (res.err || "")); return; }

        for (let k in elements.fields) {
            const el = elements.fields[k];
            if (!el) continue;
            if (el.type === "checkbox") el.checked = conf[k] === "1";
            else el.value = conf[k] || "";
        }
        const count = Math.max(1, Math.min(MAX_SHARES, parseInt(conf.SHARE_COUNT || "1", 10) || 1));
        const loadedShares = [];
        for (let i = 1; i <= count; i += 1) {
            loadedShares.push({
                name: conf[`SHARE_${i}_NAME`] || "",
                path: conf[`SHARE_${i}_PATH`] || "",
                readOnly: conf[`SHARE_${i}_READ_ONLY`] === "1",
                enabled: conf[`SHARE_${i}_ENABLED`] !== "0"
            });
        }
        if (!conf.SHARE_COUNT) {
            loadedShares[0] = {
                name: conf.SHARE_NAME || "",
                path: conf.SHARE_PATH || "",
                readOnly: conf.READ_ONLY === "1",
                enabled: true
            };
        }
        shares = loadedShares;
        renderSharesEditor();
        passwordConfigured = conf.PASSWORD_SET === "1";
        const passwordStatus = $('password-status');
        const passwordInput = $('auth-password');
        if (passwordStatus) {
            passwordStatus.textContent = passwordConfigured ? t("passwordSet") : t("passwordNotSet");
            passwordStatus.className = "small " + (passwordConfigured ? "ok" : "warn");
        }
        if (passwordInput && document.activeElement !== passwordInput) {
            if (passwordConfigured) {
                passwordInput.value = PASSWORD_MASK;
                passwordInput.dataset.masked = "1";
            } else {
                passwordInput.value = "";
                passwordInput.dataset.masked = "0";
            }
        }
    }

    async function refreshAll() {
        await refreshStatus();
        await refreshConfig();
    }

    function utf8Hex(value) {
        const bytes = typeof TextEncoder !== "undefined"
            ? new TextEncoder().encode(value)
            : Uint8Array.from(unescape(encodeURIComponent(value)), c => c.charCodeAt(0));
        return Array.from(bytes, b => b.toString(16).padStart(2, "0")).join("");
    }

    function restorePasswordMask() {
        const input = $('auth-password');
        if (!input) return;
        if (passwordConfigured) {
            input.value = PASSWORD_MASK;
            input.dataset.masked = "1";
        } else {
            input.value = "";
            input.dataset.masked = "0";
        }
    }

    async function applyPassword() {
        const input = $('auth-password');
        if (!input) return;
        const value = input.value;
        if (input.dataset.masked === "1" || value === PASSWORD_MASK) return;
        if (!value) {
            if (passwordConfigured) {
                restorePasswordMask();
                return;
            }
            setLiveApplyState(t("passwordEmpty"), "warn");
            return;
        }
        setLiveApplyState(t("passwordApplying"), "warn");
        await flushPendingFields();
        await applyQueue;
        const res = await exec(`sh ${scriptTool} set_password_hex ${utf8Hex(value)}`);
        if (res.e === 0) {
            passwordConfigured = true;
            restorePasswordMask();
            setLiveApplyState(t("passwordApplied"), "ok");
            showToast(t("passwordApplied"));
            await refreshAll();
        } else {
            setLiveApplyState(t("passwordFailed"), "warn");
            setLog((res.s || "") + (res.err ? ("\nERR:\n" + res.err) : ""));
        }
    }

    async function action(cmd, toast) {
        showToast(toast);
        const res = await exec(`sh ${scriptTool} ${cmd}`);
        if (res.s || res.err) setLog((res.s || "") + (res.err ? ("\nERR:\n" + res.err) : ""));
        await refreshAll();
    }


    $('btn-start').onclick = () => action("start", t("starting"));
    $('btn-stop').onclick = () => action("stop", t("stopping"));
    $('btn-restart').onclick = () => action("restart", t("restarting"));
    $('btn-log').onclick = async () => {
        setLog(t("reading"));
        const res = await exec(`sh ${scriptTool} log`);
        setLog((res.s || "") + (res.err ? ("\nERR:\n" + res.err) : ""));
    };
    $('btn-conf').onclick = async () => {
        setLog(t("reading"));
        const res = await exec(`sh ${scriptTool} conf`);
        setLog((res.s || "") + (res.err ? ("\nERR:\n" + res.err) : ""));
    };
    $('btn-status-text').onclick = async () => {
        const res = await exec(`sh ${scriptTool} status_text`);
        setLog((res.s || "") + (res.err ? ("\nERR:\n" + res.err) : ""));
    };
    $('btn-refresh-card').onclick = async () => {
        await exec(`sh ${scriptTool} refresh_card`);
        await refreshAll();
        showToast(t("cardRefreshed"));
    };
    $('btn-force-stop').onclick = () => action("stop", t("stopping"));
    const addShareButton = $('btn-add-share');
    if (addShareButton) {
        addShareButton.addEventListener("click", () => {
            if (shares.length >= MAX_SHARES) return;
            shares.push({ name: "", path: "", readOnly: false, enabled: true });
            renderSharesEditor();
            const inputs = document.querySelectorAll('#shares-editor .share-name-input');
            if (inputs.length) inputs[inputs.length - 1].focus();
        });
    }

    document.querySelectorAll('[data-tab]').forEach(b => {
        b.onclick = () => {
            document.querySelectorAll('.tab-btn, .tab-content').forEach(el => el.classList.remove('active'));
            b.classList.add('active');
            $('tab-' + b.dataset.tab).classList.add('active');
            if (b.dataset.tab === 'logs') $('btn-log').click();
        };
    });

    document.querySelectorAll('[data-theme-btn]').forEach(b => {
        b.onclick = () => setTheme(b.dataset.themeBtn);
    });

    Object.keys(elements.fields).forEach(key => {
        const el = elements.fields[key];
        if (!el) return;

        if (el.type === "checkbox" || el.tagName === "SELECT") {
            // Android 11 WebView 上连续 WebUI exec 容易卡；合并切换后再应用。
            el.addEventListener("change", () => queueFieldApply(key, 500));
        } else {
            // 文字字段不在每次输入时保存/重启，避免输入路径/名称时反复 fork shell 与重启 smbd。
            el.addEventListener("change", () => queueFieldApply(key, 300));
            el.addEventListener("keydown", event => {
                if (event.key === "Enter") {
                    event.preventDefault();
                    queueFieldApply(key, 0);
                    el.blur();
                }
            });
        }
    });

    const passwordInput=$('auth-password');
    if(passwordInput){
        passwordInput.addEventListener("focus", () => {
            if (passwordInput.dataset.masked === "1") {
                passwordInput.value = "";
                passwordInput.dataset.masked = "0";
            }
        });
        passwordInput.addEventListener("blur", () => {
            if (passwordInput.value) applyPassword();
            else restorePasswordMask();
        });
        passwordInput.addEventListener("keydown", event => {
            if(event.key === "Enter"){
                event.preventDefault();
                if (passwordInput.value) applyPassword();
                else restorePasswordMask();
                passwordInput.blur();
            }
            if(event.key === "Escape"){
                event.preventDefault();
                restorePasswordMask();
                passwordInput.blur();
            }
        });
    }

    const languageSelect=$('language-select');
    if(languageSelect){
        languageSelect.value=lang;
        languageSelect.onchange=()=>{
            applyLang(languageSelect.value);
            showToast(languageSelect.options[languageSelect.selectedIndex].text);
        };
    }

    applyLang(lang);
    refreshAll().catch(e => setLog(t("initFail") + "\n" + e));
    const refreshOnForeground = () => {
        if (document.visibilityState !== "hidden" && !applyInProgress && pendingKeys.size === 0)
            refreshStatus().catch(e => setLog(String(e)));
    };
    document.addEventListener("visibilitychange", refreshOnForeground);
    window.addEventListener("focus", refreshOnForeground);
})();
