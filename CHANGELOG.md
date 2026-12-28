# v1.6（2026-12-28）

> **⚠️ 重要迁移提示：本版本将配置存储从 `config.conf` 切换为 `config.json`，并保留对 `v1.5.3` 及更早版本 `config.conf` 的一次性自动迁移（迁移成功后会删除旧 `config.conf`）。再下一个版本（`v1.6.1` 或 `v1.7`）将不再保留 `config.conf` 兼容，请先升级到 `v1.6` 完成迁移。**

- 配置存储切换为结构化 `config.json`（含 `shares` 数组，`0600` 原子写入），保留一次性 `config.conf` → `config.json` 自动迁移并在完成后删除旧 `config.conf`。
- 新增 `smbctl get_flag AUTO_START|ENABLED`；`customize.sh` 与 `hotinstall.sh` 改为通过 `smbctl` 读取/初始化配置，不再直接 `sed` 解析配置文件。
- 移除 `control.sh` 转发壳，WebUI（`api.ts`）、`action.sh` 与 `customize.sh` 改为直接调用 `bin/smbctl`。
- 移除 `boot_auto_start` 死代码、`retire-legacy` 子命令、`clean_legacy_watch_lock`、`MT_COMPAT_MODE`、旧单共享字段别名（`SHARE_NAME`/`SHARE_PATH`/`READ_ONLY`）以及旧版文件清理逻辑。
- 移除 WSD 多播锁 Java 回退（`smbwsdlock.dex`），统一使用原生 `smbwsdlock` 并改用 Rust `Command` + `setsid` 直接启动（去掉 `/system/bin/sh` 包装壳）；移除不再使用的 `os::processes_cmdline`。
- 精简 `status` JSON：移除顶层冗余单共享与旧格式字段，`netwatchVersion` 改名为 `smbctlVersion`，同步更新 WebUI。
- 移除旧兼容脚本 `build/tools/samba_android/package-static-smbclient.py`；测试脚本统一使用 `SHARE_COUNT` / `SHARE_1_*` 新字段。
- 正式版版本为 `v1.6`（`versionCode 75`）；Rust 管理核心保持 `1.0.0`，WebUI 保持 `1.1.0`。

# v1.5.3（2026-12-26）

- WebUI 迁移至 Svelte 5 runes 语法，清理全部 24 个 legacy 警告（`svelte-check` 0 errors / 0 warnings）。
- 拆分 `smbctl` 的 `main.rs`，将发现服务、配置模板渲染与状态/卡片生成分别独立为 `discovery.rs`、`smbconf.rs` 和 `status.rs`。
- Rust 管理核心更新 `md4` 至 `0.11.0`（同步 `digest 0.11.3`、`block-buffer 0.12.3`、`crypto-common 0.2.2`、`const-oid 0.10.3`、`hybrid-array 0.4.16`，移除 `generic-array` 与 `version_check`），并同步 `vendor/`、`licenses/third-party/rust/` 与 `NOTICE.md`。
- `native/test_android.py` 的 `smbclient` 路径改为可通过 `--smbclient` 参数或 `SMBCLIENT` 环境变量指定。
- 正式版版本为 `v1.5.3`（`versionCode 74`）；Rust 管理核心保持 `1.0.0`，WebUI 保持 `1.1.0`。

# v1.5.2（2026-12-25）

- 优化 `smbctl` 运行期开销：`App::log()` 仅在日志轮转时扫描日志目录，日常上限检查继续由监听器每 30 秒执行一次。
- 合并 `/data/media/0` 根目录与子目录的 inotify 监听到 `media_scan`，移除重复的根目录 FUSE 监听 fd，并跳过模块自身的刷新临时文件事件；`media_scan` 启动时检测一次 FUSE 支持状态并复用结果，减少文件事件热路径的重复 `statfs` 调用。
- 精简 `smbctl watch` 主循环：每轮循环合并为一次配置、网络与共享目录状态快照，减少重复读取并收窄状态竞态窗口。
- 区分设备名称同步的核心系统键与厂商可选键（联想 ZUI `Settings.System.key_device_major_name` 与 Oplus `ro.vendor.oplus.market.enname`）；厂商可选键在非对应设备上未写入时不再把整体同步标记为失败，改为在日志中单独说明。
- 统一安装与热更新脚本：`hotinstall.sh` 改为 `rm -rf "$MODDIR/logs"` 以兼容旧版真实目录残留；`customize.sh` 非 KSU 热更新清理列表补充 `CHANGELOG.md` 和 `THIRD_PARTY_NOTICES.md`。
- WebUI `SelectField` 的 `role="listbox"` 容器补充 `tabindex="-1"`，修复无障碍检查警告。
- README 贡献者新增 Gemini。
- 正式版版本为 `v1.5.2`（`versionCode 73`）；Rust 管理核心保持 `1.0.0`，WebUI 保持 `1.1.0`。

# v1.5.1（2026-12-24）

- 增加联想 ZUI 系统设备名称同步支持：写入 `Settings.System.key_device_major_name` 和 `Settings.Secure.bluetooth_name`，修复开启“同步系统设备名称（DHCP）”后，重启时模块的 WSD 设备名没有更新到联想设置页“本机名称”的问题。
- 移除已无调用方的 `network_watch.sh` 旧入口，监听器统一由 `smbctl watch` 管理。
- 模块 ZIP 不再包含内部 `sha256sum.txt`，整包校验使用发布目录的 `.zip.sha256` 文件。
- WebUI 升级到 `1.1.0`：配置备份与恢复并入维护中心；运行状态改为详细的图形化诊断视图，诊断信息改为完整状态 JSON；“刷新状态与卡片”统一到日志与状态标题栏。
- WebUI 新增统一 Material 风格下拉框，替换认证方式、协议和语言的原生选择框；长日志/诊断弹窗按屏幕安全区限高，标题与底部按钮固定，正文独立滚动。
- 修复日志保留：`module.log.1` 轮转后不会被通用 1 MiB 截断误清空；自动删除 `log/cores` 下的崩溃转储；诊断报告严格保留最近 5 份，并补齐模块日志中的 Samba 辅助、wsdd2、wsdlock 日志。
- 更新 GnuTLS 至 3.8.14、Nettle 至 4.0，并新增外部 Libtasn1 4.21.0 依赖；GMP 6.3.0 保持不变。GnuTLS 3.8.14 包含三项安全修复，六个 Samba 服务器 ELF 已重新编译并静态链接。
- Rust 管理核心更新 libc 至 0.2.192（serde_json 保持 1.0.157），并同步 vendor。
- 正式版版本为 `v1.5.1`（`versionCode 72`）；Rust 管理核心保持 `1.0.0`，WebUI 升至 `1.1.0`。

# v1.5（2026-12-20）

- 修复 SMB 写入 Download 等非根目录子目录后，MediaProvider FUSE 视图仍缓存为 0 字节的问题：FUSE 属性刷新扩展到嵌套路径，新建普通目录会递归纳入监听，并由目录监听器在文件关闭或移入后触发；Android 和隐藏目录仍排除。
- 模块版本调整为 `v1.5`（`versionCode 71`）；Rust 管理核心保持 `1.0.0`。

# v1.4（2026-12-20）

- 网络访问支持“仅局域网（推荐）”“所有网络接口”“自定义接口”三种模式；仅局域网自动跟随当前可信局域网，自定义模式按当前接口勾选，保留手动接口列表。
- 新增结构化 `interfaceDetails`；状态页显示接口名称，IP 默认隐藏；多接口横排放不下时逐行显示；loopback 仅保留运行时绑定，不在接口列表显示；首页和高级页的刷新按钮统一放在卡片标题栏。
- 状态刷新由可见性、焦点、网络状态及连接变化事件触发，无定时轮询。
- WSD 为每个可信局域网接口独立运行，接口变化时只重启新增或移除的实例；清理无效的 `testparm` 查询并修正主机名初始化。
- 复制地址优先显示设备名地址，IP 地址列在下方；复制弹窗仅滚动地址内容，关闭按钮固定可见。
- 诊断信息新增网络访问模式、当前接口、网络变化监测模式、WSD 接口；状态接口新增 `wsdInterfaces`，文档同步更新。
- watcher 增加 30 秒一次日志上限兜底检查；运行日志超过 1 MiB 自动截断，诊断报告仅保留当前开机最近 5 份。
- WebUI 更新 Svelte 5.62.0 并重新构建三语界面；Rust 核心更新 libc 0.2.191、serde_json 1.0.157 并同步 vendor。
- 构建脚本统一记录实际编译参数，新增 Samba server-only 构建范围，wsdd2/smbwsdlock 启用 strip；Samba 固定 `/data/adb/android-smb-server` 前缀并规范化编译路径，六个服务器 ELF 已重新生成。
- 模块版本调整为 `v1.4`（`versionCode 70`）；Rust 管理核心保持 `1.0.0`。

# v1.3（2026-12-19）

**重要：模块 ID 已从 `smbdwebui` 改为 `android-smb-server`。新包会作为新模块安装，不会自动替换或卸载旧模块，旧数据目录 `/data/adb/smbdwebui` 也不会自动迁移。**

- 旧用户请先在旧模块 WebUI 导出配置，并备份旧目录的 `config.conf`、`runtime/private/smbpasswd`、`runtime/private/username.map` 和 `runtime/private/secrets.tdb`；更新后停止或禁用旧模块，在新模块设置 SMB 密码并导入配置，或把上述文件复制到 `/data/adb/android-smb-server/` 对应位置。确认新模块正常后再卸载旧模块；旧模块卸载会删除 `/data/adb/smbdwebui`。配置备份不包含密码哈希。
- 模块名称改为 `Android SMB Server`。
- 运行时数据目录固定为 `/data/adb/android-smb-server`；模块路径、WebUI、Samba 运行时路径、通知和 WSD 标识均已与模块 ID 解耦。
- Samba 升级到安全更新版本 4.25.4 并重新编译；模块目录和默认日志目录改为通过 `ANDROID_SMB_LIBEXECDIR`、`ANDROID_SMB_LOGFILEBASE` 在运行时注入。
- 通知和 WSD 使用独立命名空间，避免与原项目共用全局标识。
- 设置和高级页面改为单列卡片布局，宽屏下沿用统一的 1040px 页面宽度，避免双列卡片高度不一致造成的错位。
- 模块版本调整为 `v1.3`（`versionCode 69`）；Rust 管理核心保持 `1.0.0`。

# v1.2（2026-12-19）

- 支持 KernelSU 原生热安装：升级时先停止旧服务，模块目录切换后由 `hotinstall.sh` 激活并验证，保持原有运行状态与配置，无需重启。
- 首页移除单独的主共享地址，只保留每个共享卡片的地址复制；复制地址按钮右对齐，复制弹窗始终显示真实地址。
- 首页隐私信息改为一个总控眼睛，统一显示或隐藏用户名和接口列表中的 IP；状态行标签与右侧值对齐。
- 模块卡片描述只保留状态、内网 IP 和认证模式，不再写入共享路径、共享名或用户名。
- 修复不受 Samba 4.25 支持的 `SMB3_10` 协议配置；旧配置和旧备份自动迁移为 `SMB3_11`。
- 模块版本调整为 `v1.2`（`versionCode 68`）；Rust 管理核心保持 `1.0.0`。

# v1.1（2026-12-18）

- WebUI 全面优化：四栏布局、首页精简、主题与语言移至更多、接口设置说明弹窗。
- 首页支持主共享地址和已启用共享的 SMB／Windows 地址复制，IP 与用户名默认隐藏。
- 新增监听范围、配置备份与恢复（剪贴板 JSON，含校验）和实际配置文件路径提示。
- 精简设置提示，成功提示自动消失；新增密码缺失提醒、诊断信息补充 WSD／NetBIOS 状态与复制。
- 修复 WebView 异步调用导致的状态读取失败，以及状态点、开关和标签对齐问题。
- 模块版本调整为 `v1.1`（`versionCode 67`）；Rust 管理核心保持 `1.0.0`。

# v1.0（2026-12-17）

- 新增独立的 `AUTO_RECONNECT` 开关，默认关闭；与 `AUTO_START` 分离，`AUTO_START` 只控制开机流程。
- `AUTO_RECONNECT=1` 时，服务运行中断网会停止 smbd、RPC、WSD、nmbd 和多播锁，保留随本次开机运行的低功耗 watcher 并保持 `ENABLED=1`；可信网络恢复后重新检查存储和认证并启动 SMB。
- 支持无网络手动启动：`AUTO_RECONNECT=1` 时写入 `ENABLED=1`、拉起 watcher 并等待网络；`AUTO_RECONNECT=0` 保持原来的失败提示。
- 手动停止始终写入 `ENABLED=0` 并终止 watcher。关闭 `AUTO_RECONNECT` 时，运行中的 SMB 不立即停止，下一次断网才按关闭状态处理；若已经在等待网络则立即结束等待并停止 watcher；等待存储或密码时保持等待。
- 当前开机由 `AUTO_START=1` 拉起的 watcher 不因运行中关闭 `AUTO_START` 而退出，当前开机继续等待网络并在恢复后启动；只有下次开机不再拉起。当前开机的接口绑定判断也保留本次开机启动时的 `AUTO_START`。
- 低功耗等待期间只保留网络和配置监听；媒体扫描、FUSE 监听和存储属性监听按需启停，断网时停止 SMB 相关进程并释放多播锁。
- 通知新增“已暂停，等待可信网络”状态；开机无网络也会显示；手动停止显示“已停止”，网络恢复后显示“正在运行”。
- 修复运行中切换 `AUTO_START`/`AUTO_RECONNECT` 被误判为配置变更并重启 SMB 的问题。
- 修复 `AUTO_RECONNECT=0` 且无网络时，等待密码过程中设置密码会中断 watcher 的问题；现在保留原 watcher 并继续等待网络。
- 在 OnePlus 8T（Android 14／APatch）实测断网暂停与恢复、无网络手动启动、手动停止、关闭开关、等待网络/密码、运行中开关变更和模拟开机流程；Rust 单元测试 28 项通过，系统通知由维护者手动验证。
- 模块版本调整为 `v1.0`（`versionCode 66`）；Rust 管理核心为 `1.0.0`。

# v0.8（2026-12-16）

- 修复 Android 17 下经 SMB 写入根目录后，`/storage/emulated/0` 显示 0 字节的问题：watcher 在文件关闭后用硬链接加 FUSE 原子替换刷新属性，启动时也会扫描并修复已有错误文件；共享数据路径仍使用 `/data/media/0`，不整体切换到 FUSE。
- 修复 SMB 删除文件后 FUSE 仍显示旧文件、MediaStore 仍有旧记录的问题：删除事件会清除 FUSE ghost，并对被删除的媒体路径触发媒体库扫描。
- 共享设置新增逐共享启用开关（`SHARE_n_ENABLED`）：可保存但不启用的共享，关闭后不写入 `smb.conf`、不参与存储等待和目录监听；默认开启，旧配置自动兼容。关闭所有共享时服务仍可运行，但不会暴露任何共享。
- FUSE 修复增加挂载类型检测：仅对 `statfs` 识别为 FUSE 的 `/storage/emulated/0` 执行根目录属性刷新和删除 ghost 清理；旧版 Android 的 sdcardfs 等非 FUSE 挂载只记录一行跳过。
- 精简日志：日志只保留本次开机期间的内容，重启时自动清除并移除历史归档；删除成功不再逐文件写日志，FUSE 启动只记录启用或跳过一行。
- 增加日志写入保护：非 `module.log` 的运行日志/诊断文件单文件超过 1 MiB 时自动截断；媒体扫描的 `am broadcast` 子进程增加 30 秒超时，超时记录一行失败日志后继续处理，避免扫描线程永久阻塞。
- 新增媒体库自动扫描：监听内部存储非 Android、非隐藏目录中的媒体文件，批量触发 MediaStore 扫描；根目录媒体文件也支持启动扫描和新文件扫描。跳过 `.thumbnails` 等 MediaProvider 隐藏目录，避免扫描器自触发。
- 验证 FUSE 根目录修复、SMB 写入后立即读取校验、根目录/Music/新建子目录媒体自动入库；共享写入性能仍走底层路径。
- 在 OnePlus PLK110（Android 17／KernelSU）验证 FUSE 修复、媒体扫描、删除清理和共享启用开关；在 OnePlus 8T（Android 14／APatch）验证 v0.7 升级、FUSE 挂载检测、根目录写入/删除、日志重启清理和日志截断；Rust 单元测试 26 项通过。
- 模块版本调整为 `v0.8`（`versionCode 65`）；Rust 管理核心为 `0.8.0`。

# v0.7（2026-12-15）

- Samba 更新至 4.25.3，包含 SMB 会话重新认证和 SMB3 签名相关安全修复；AES-128-GMAC 签名被移除，默认使用 AES-128-CMAC 和 HMAC-SHA256。
- 重新加入可选 `nmbd`：WebUI 新增“启用 NetBIOS 名称服务（nmbd）”开关，配置项 `NETBIOS_ENABLED` 默认关闭。
- 启用时生成 `disable netbios = no`，并随 SMB 服务启停 `nmbd`；保持现有 SMB 最低协议和端口配置，不启用 SMB1。
- 启用 NetBIOS 时设备名称限制为 1～15 位 ASCII 字母、数字或连字符，且不能以连字符开头或结尾。
- 安装结束提示在模块管理器暂时无法打开 WebUI 时可能需要重启一次，并移除旧的“无需重启”和“通用重启提示”文案。
- 在 OnePlus 8T（ColorOS 14／APatch）验证 nmbd 启停、Windows NBNS 查询、SMB2/3 访问、服务停止/启动和 16 字符名称拒绝行为；关闭 NetBIOS 后 NBNS 不再响应。
- 模块版本调整为 `v0.7`（`versionCode 64`）；Rust 管理核心调整为 `0.7.0`。

# v0.6（2026-12-15）

- 新增 WebUI 开关“同步系统设备名称（DHCP）”，默认关闭；仅自定义 WSD 名称时生效，默认名称不修改。
- 开机及修改 WSD 名称／打开开关时同步 `Settings.Global.revise_device_name`、`global device_name`、`ro.vendor.oplus.market.enname` 和 `net.hostname`；单项失败不中止后续写入。
- 开机同步等待 `sys.boot_completed` 与 Settings 就绪；WebUI 修改后提示重连 Wi‑Fi；WSD 名称限 1～63 位 ASCII 字母、数字或连字符，不能以连字符开头或结尾。
- 在 OnePlus 8T（ColorOS 14／APatch）与 Ace 5 Pro（ColorOS 17／KernelSU）验证设备名称同步；ColorOS 17 重连 Wi‑Fi 后 DHCP 请求与路由器租约均使用新名称。
- 模块版本调整为 `v0.6`（`versionCode 63`）；Rust 管理核心调整为 `0.6.0`。

# v0.5（2026-12-15）

> v0.5 发布包使用 `SMB-Server-V0.5.zip` 命名；ZIP SHA256 写入 GitHub Release 说明，不另行上传 `.sha256` 附件。`update.json` 指向 v0.5 Release，v0.4 Release 历史资产保持不变。

- 新增 `THIRD_PARTY_NOTICES.md` 和 `licenses/`，整理 Samba、构建依赖、Rust 依赖、原上游项目和通知组件的许可证与来源。
- 仓库级许可表述改用 GPLv3；保留上游 Rust 组件原有的 `GPL-3.0-or-later` 声明。
- 新增 Windows 网络发现（WSD）支持：内置 `wsdd2`，WebUI 增加 `WSD_ENABLED` 开关；WSD 设备名称沿用兼容键 `NETBIOS_NAME`。
- Android 10～17 使用原生 `smbwsdlock` 进程持有 Wi‑Fi `MulticastLock`（实测 PSS 约 0.9 MB）；Android 9 或原生失败时回退 `smbwsdlock.dex`/app_process（约 48 MB）。
- 开机自启改为等待模式：刚开机没有可信局域网或共享存储尚未解锁时保持等待，网络出现且存储解锁后自动启动；等待期间关闭 `AUTO_START` 或手动停止会取消。
- 在 APatch（Android 14／OnePlus 8T）验证模块安装、服务、CLI、原生多播锁、WSD 发现和开机等待；APatch 模块列表识别到 WebUI（`web=true`），但页面未实际打开验证。
- 卸载清理改为停止服务/监听器后删除整个 `/data/adb/smbdwebui`（含配置、密码哈希、passdb、日志与运行时数据），并清除模块通知/通知频道；重新安装从默认配置开始。
- WebUI 的“强制停止 smbd”改为“停止全部相关服务”，明确其与主停止流程都会停止 `smbd`、RPC、WSD 发现、多播锁和监听器；WSD 文案说明多播锁不修改系统 Wi‑Fi/网络设置且停止后释放，但可能略增唤醒耗电。
- 停止流程清理 Samba 已退出 worker 遗留的 `runtime/private/msg.sock` 与 `runtime/ncalrpc/np` socket 文件，避免多次启停后持续累积。
- 清理已停用的 `notify.sh`、注释掉的旧启动/监听逻辑及失效代码注释；模块包不再包含该脚本，通知仍由 `smbctl` 直接调用 Dex。
- 项目/GitHub 仓库更名为 `Android-SMB-Server-Module`；后续 ZIP 文件使用 `SMB-Server-V{版本}.zip` 命名。
- 修复安装/热更新时 `bin/wsdd2` 未设置可执行权限，导致 `smbctl` 启动检查失败的问题。
- 模块版本调整为 `v0.5`（`versionCode 62`）；Rust 管理核心调整为 `0.5.0`。
- 打包脚本会随附第三方通知、第三方许可证和 Rust 依赖许可证。
- 当前真机验证覆盖 Android 14（APatch）和 Android 17（KernelSU）；Android 9 回退、其他管理器与第三方 WebUI 宿主尚未逐一验证。

# v0.4（2026-12-15）

> 本版本基于原作者 YAWAsau 的 `Android-_SMB_For_KSU` v0.3.17 继续开发；此前开发阶段没有单独发布，所有改动合并记录在本版本。原版 v0.3.17 的更新记录保留在文末。

## 共享与配置

- WebUI 支持维护多个共享（最多 32 个）：添加、删除，并逐个配置共享名称、路径和只读状态。
- 默认共享改为内置存储 `InternalStorage` → `/storage/emulated/0`，默认读写；删除 SD 卡自动探测，不再自动追加 `[SDCard]`。
- 旧版单共享字段 `SHARE_PATH`、`SHARE_NAME`、`READ_ONLY` 保留为第 1 个共享的兼容别名，自动迁移，不覆盖已有配置。
- 共享名称与路径校验；启动或重启准备配置时创建缺失目录，失败时显示实际错误。

## WebUI

- 管理核心、默认卡片文案、WebUI 默认语言与 README 改用简体中文；保留 `zh-Hant` 和英文。
- WebUI 多共享编辑、设置自动保存，以及需要重启的配置在服务运行时自动应用。
- 修复 WebUI 修改配置触发重启时偶尔显示“已停止”的竞态；`status`、`status_text`、`diagnose`、`is_running` 与启停/重启使用同一控制锁。
- 通知开关切换不再触发 SMB 服务重启。

## 启停、网络与进程

- `AUTO_START` 开机自启动开关恢复显示并生效：v0.4 时只有存在可信局域网才启动；v0.5 起改为等待网络与共享存储解锁。
- 断网后 3 秒复核；确认仍无可信局域网时停止 Samba、RPC 辅助进程并刷新卡片，监听器退出。之后重新联网不会自动启动。
- 移除旧的等待网络状态；相关启停路径改为直接复位。
- `smbd`、监听器与通知子进程使用独立会话，并尝试迁入根 cgroup，避免被模块管理器进程组连带杀死。
- 生成配置时 `interfaces` 始终包含 `127.0.0.1/8`（loopback）；`BIND_INTERFACES=1` 或 `AUTO_START=1` 时使用 `bind interfaces only = yes`。

## 通知

- 系统通知改为可选总开关，默认关闭。
- 开启后仅保留一条 `SMB Server` 通知：启动成功显示“正在运行”，停止后更新为“已停止”。
- 每次发送启动一次性 `app_process` 调用通知 Dex，使用独立会话和根 cgroup，最多等待 3 秒，无常驻通知进程。
- 关闭通知开关后不再发送新通知；已显示的通知需要手动划掉。
- 通知渠道名改为英文 `SMB Server`，渠道说明和兜底标题同步英文化；Rust 传入的通知标题为 `SMB Server`，正文为简体。
- 通知开关与通知渠道文案更新不会触发 SMB 服务重启。

## 模块卡片与安装更新

- 模块卡片随服务启停、网络变化与卡片刷新更新服务状态、共享路径、SMB 地址和认证模式。
- 更新已有模块时保留更新前的模块卡片描述；更新前服务未运行时不会在安装结束立即刷新，等下次启动/重启再写入当前状态。
- 默认包描述移除固定的“模式：Guest匿名”。
- 安装完成后立即激活模块。

## 版本、构建与文档

- 模块版本 `v0.4`（`versionCode 61`）；Rust 管理核心 `0.4.0`。
- 通知 Dex 使用便携 JDK 17 与 Android SDK platform 36／build-tools 36.0.0 重新编译；五个 Samba ELF 复用原有预编译产物，没有重新编译 Samba。
- 使用便携构建工具链，不安装 Android Studio，不写入持久环境变量。
- GitHub 仓库在 v0.4 时更名为 `Android-SMB-Server-For-KernelSU`（v0.5 起为 `Android-SMB-Server-Module`）；About 描述、README 与更新日志统一为简体中文。
- 新增模块自动更新支持：`module.prop` 增加 `updateJson`，仓库根目录增加 `update.json`，指向本仓库 v0.4 GitHub Release 的 ZIP 与更新日志；旧版本需手动安装一次带 `updateJson` 的版本后才能启用后续自动更新。
- README 改为简体中文，补充 loopback、`AUTO_START`／`bind interfaces only`、通知开关、模块卡片刷新说明。
- README 增加维护说明和贡献者名单：Neet、DeepSeek（AI 编程助手）。
- 清理旧开发阶段记录与未使用的项目文件：合并此前未单独发布的开发改动，统一归入本版本；更新 `SOURCE_SHA256SUMS.txt`。

## 验证

- Rust `smbctl 0.4.0` 交叉编译通过；通知 Dex 已用 `dexdump` 检查渠道字符串；ZIP 包内 30 项文件哈希校验通过；安装脚本通过 `bash -n` 语法检查。
- 未进行新的真机验收；状态竞态、通知渠道名称和模块管理器卡片缓存的设备端行为仍需实机确认。

---

# 上游 v0.3.17（原作者记录）

SMB 管理后端迁移至单一 Rust ELF，保留 Samba 4.25.0 数据传输引擎与既有账号密码。

- 状态查询、设置解析与原子保存、启停锁、进程身份与监听 socket 验证整合进 smbctl。
- rtnetlink、inotify、pidfd 与 CE 属性事件驱动；健康待机无固定轮询。属性等待内建于 Rust，移除 netwatch、ntlmhash、propwait 旧 ELF。
- 修正开机解密等待、共享路径初始化、日志按开机轮换，以及 MT_COMPAT_MODE 旧设置升级兼容。安装失败显示实际错误。
- 修正 Android robust mutex 不可用时的 Samba 日志，更新通知组件与图标，保留真正的错误输出。
- NDK r30/API 28，ARM64；Rust ELF LOAD/RELRO 16 KiB 对齐。

验证：16 个 Android 单元测试、Guest 上传下载、账号密码及错误密码、进程崩溃恢复、设置事件、停止持续性通过；健康待机 CPU 增量为零的采样通过。以报告者设置重现旧版失败，修正版自检与设置保存通过。

兼容范围：仍使用 NTLMv2；Rust 迁移不等于淘汰 NTLM。需要内核提供可用 pidfd（含权限）、rtnetlink、inotify，API 28 不代表所有旧内核皆兼容。其他 ROM、群友设备完整升级仍需实测。

附件含可刷入 ZIP、源码与构建数据包及 SHA256。Source 包含项目与 vendor 依赖；第三方来源／下载需求以 README 构建说明为准。
