# Android-SMB-Server-Module

在已获取 Root 权限的 Android 设备上运行 Samba `smbd`，通过 445 端口提供 SMB 服务，并使用模块 WebUI 管理共享、认证、协议、网络接口与日志。

- 当前版本：`v1.5.1beta1`
- versionCode：`71`
- 模块名称：`Android SMB Server`
- 模块 ID：`android-smb-server`
- Rust 管理核心：`1.0.0`
- 作者：Neet
- 上游项目：`YAWAsau/Android-_SMB_For_KSU`
- 架构：`arm64-v8a`
- Samba：`4.25.4`
- GnuTLS：`3.8.14`
- Nettle：`4.0`
- Libtasn1：`4.21.0`
- Samba 六个服务 ELF（`smbd`、`nmbd` 与四个 RPC 辅助程序）已使用 NDK r30、API 28 重建

> **安全警告**：当前默认配置使用 Guest 匿名认证，并把整个内部存储 `/storage/emulated/0` 以读写方式共享。任何能访问手机局域网 IP 和 TCP 445 端口的设备，都可以读取、修改或删除内部存储中的文件。建议立即改用账号密码模式，并按需缩小共享范围。不要把 TCP 445 直接暴露到互联网。

## 免责声明与隐私

- 本项目按“现状”提供，不作任何明示或暗示的保证，使用风险自负。
- 模块以 root 权限运行。Guest 认证、共享根目录或 `/data` 等配置可能暴露或破坏设备数据；请自行使用强密码、限制共享范围与局域网访问，不要将 SMB 服务暴露到公网。
- 请自行备份重要数据。FUSE、MediaStore、批量删除、第三方应用或并发操作可能造成文件属性、媒体库或数据异常，维护者不承担因此产生的数据丢失或设备损坏责任。
- 模块不内置远程遥测；WSD/NetBIOS 会按配置在局域网广播设备信息，日志与诊断文件可能包含路径、IP、设备名等本地信息，分享前请自行检查并脱敏。
- 第三方 Root 管理器、ROM、系统升级及 SMB 客户端的兼容性和行为不在保证范围内；请遵守当地法律法规并自行评估使用场景。

## 维护说明

作者没有编程基础，目前对 GitHub 还不太会用，暂时没有能力做更进一步的维护或功能开发，但会慢慢学习，尽量保持现有功能可用。本项目基于原作者 YAWAsau 的作品继续开发。如果遇到问题，欢迎通过 Issue 反馈；受个人能力所限，回复和处理可能较慢，也欢迎熟悉相关技术的朋友指正。

## 上游来源与署名

本项目是 [YAWAsau/Android-_SMB_For_KSU](https://github.com/YAWAsau/Android-_SMB_For_KSU) 的衍生作品，Git 历史保留上游原始提交、作者和许可证声明。原作者、代码基线、当前维护者和 GPLv3 义务见 [NOTICE.md](NOTICE.md)。本项目独立维护，不代表上游官方发布。

## v1.5.1beta1（2026-12-24）主要改动

- 增加联想 ZUI 系统设备名称同步支持：写入 `Settings.System.key_device_major_name` 和 `Settings.Secure.bluetooth_name`，修复开启“同步系统设备名称（DHCP）”后，重启时模块的 WSD 设备名没有更新到联想设置页“本机名称”的问题。
- 更新 GnuTLS 至 3.8.14、Nettle 至 4.0，并新增外部 Libtasn1 4.21.0 依赖；GMP 6.3.0 保持不变。GnuTLS 3.8.14 包含三项安全修复，六个 Samba 服务器 ELF 已重新编译并静态链接。
- Rust 管理核心更新 libc 至 0.2.192（serde_json 保持 1.0.157），并同步 vendor；WebUI 无改动。
- 测试版版本为 `v1.5.1beta1`（`versionCode 71`）；Rust 管理核心保持 `1.0.0`。

## v1.5（2026-12-20）主要改动

- 修复 SMB 写入 Download 等非根目录子目录后，MediaProvider FUSE 视图仍缓存为 0 字节的问题：FUSE 属性刷新扩展到嵌套路径，新建普通目录会递归纳入监听，并由目录监听器在文件关闭或移入后触发；Android 和隐藏目录仍排除。
- 模块版本调整为 `v1.5`（`versionCode 71`）；Rust 管理核心保持 `1.0.0`。

## v1.4（2026-12-20）主要改动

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

## v1.3（2026-12-19）主要改动

- 模块名称改为 `Android SMB Server`。
- 模块 ID 改为 `android-smb-server`，运行时数据目录固定为 `/data/adb/android-smb-server`；模块路径、WebUI、Samba 运行时路径、通知和 WSD 标识均已与模块 ID 解耦。
- 从旧 ID `smbdwebui` 更新时，新包会作为 `android-smb-server` 安装，不会自动替换或卸载旧模块，旧数据也不会自动迁移；具体步骤见“安装 → 从旧模块 ID 升级”。
- Samba 已升级到安全更新版本 4.25.4 并重新编译，模块目录和默认日志目录改为运行时环境变量注入。
- 设置和高级页面改为单列卡片布局，宽屏下沿用统一的 1040px 页面宽度，避免双列卡片高度不一致造成的错位。

## v1.2（2026-12-19）主要改动

- 支持 KernelSU 原生热安装：升级时先停止旧服务，模块目录切换后自动激活并验证，无需重启。
- 首页移除单独的主共享地址，只保留每个共享卡片的“复制地址”；按钮右对齐，复制弹窗始终显示真实地址。
- 首页隐私信息改为一个总控眼睛，统一显示或隐藏用户名和接口列表中的 IP；调整状态行标签与右侧值的对齐。
- 模块卡片描述只保留状态、内网 IP 和认证模式，不再显示共享路径、共享名或用户名。
- 修复不受 Samba 4.25 支持的 `SMB3_10` 协议配置；旧配置和旧备份自动迁移为 `SMB3_11`。

## v1.1（2026-12-18）主要改动

- 重写并优化 WebUI：四栏布局、首页精简、主题与语言移至更多、接口说明与帮助。
- 首页支持主共享地址和每个已启用共享的地址复制（SMB／Windows），IP 与用户名默认隐藏。
- 新增监听范围选择、配置备份与恢复（剪贴板 JSON 及校验）、实际配置文件路径提示。
- 自动保存提示精简、成功提示自动消失；新增缺少密码提示，诊断信息补充 WSD／NetBIOS 状态和复制。
- 修复 WebView 异步调用导致的状态读取失败，以及状态点、标签和开关对齐问题。

完整历史及更早版本记录见 [CHANGELOG.md](https://github.com/hgd100000/Android-SMB-Server-Module/blob/main/CHANGELOG.md)。

## NTLM 兼容性与安全范围

本版仍为 standalone Samba 与本地 passdb。账号密码模式只允许 NTLMv2，禁用 LanMan。认证使用 RustCrypto MD4 计算 Samba 所需的 NT Hash，已有账号数据无需转换。NTLMv2 已被微软弃用，改用 Rust 计算哈希不会消除 NTLM 协议本身的风险。本版不支持 Kerberos。

参考：[微软 NTLM 淘汰方向](https://www.microsoft.com/en-us/msrc/blog/2024/12/mitigating-ntlm-relay-attacks-by-default)、[Samba ntlm auth](https://www.samba.org/samba/docs/current/man-html/smb.conf.5.html#NTLMAUTH)、[NTOWF 格式](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-nlmp/464551a8-9fc4-428e-b3d3-bc5bfb2e73a5)。

## 功能

- 内置 Samba 4.25.4 `smbd`、`nmbd` 与四个 RPC 辅助程序。
- 六个服务器 ELF 均为 ARM64 完整静态链接，无 `PT_INTERP` 或 `DT_NEEDED`。
- WebUI 支持启动、停止与重启 SMB 服务。
- 支持多个共享，每个共享单独配置名称、路径与只读状态。
- 支持 Guest 匿名模式与账号密码模式。
- 密码只保存 NT Hash，不将明文写入 `config.conf`。
- 支持自定义端口、WSD 设备名称与 Workgroup。
- 可选同步系统设备名称（DHCP）；默认关闭，只同步自定义的 WSD 设备名称。
- 内置 `wsdd2`，支持 Windows 10/11 通过 WSD 在局域网“网络”中发现本设备。
- 可选启用 `nmbd` 提供 NetBIOS 名称解析；默认关闭，使用当前设备名称，最多 15 个字符。
- 支持设置 SMB2/SMB3 最低与最高协议。
- LAN Guard：只在可信局域网接口上启动服务。
- 原生 rtnetlink、inotify、pidfd 事件监听，不使用周期轮询。
- 监听器随手动启动或开机自启流程按需拉起；断网 3 秒复核后，按 `AUTO_RECONNECT` 决定保留等待或停止退出。
- 网络恢复自动重连默认关闭；开启后断网只暂停 SMB 进程并保留低功耗监听器。
- 进程脱离管理器 cgroup，划掉管理器多任务卡片不会连带杀死 SMB 服务。
- 启动时确认服务进程实际持有监听 socket。
- Windows 目录变更即时通知。
- 系统状态通知默认关闭；开启后仅有一条运行／停止状态通知，可随时划掉。
- 支持简体中文、繁体中文与英文 WebUI；默认检测系统语言。
- WebUI 使用 Svelte 5 + Vite + 自研轻量 MD3 样式，底部四栏：状态／设置／高级／更多；需要 Android System WebView 96+。
- 模块卡片随服务启停、网络变化与卡片刷新操作更新服务状态、首个共享的 SMB 地址与认证模式。
- 支持生成诊断报告。
- 支持安装后立即启用与热更新。
- 支持 KernelSU 原生热安装；热更新后自动激活并验证服务与监听器。

## 安全设计

### LAN Guard

模块只接受可信的物理或局域网接口，例如：

- Wi-Fi
- 以太网
- Wi-Fi 热点
- USB 网络
- Bluetooth PAN
- Bridge／Bond

以下接口会被排除：

- 移动数据
- VPN
- TUN／TAP
- WireGuard
- Tailscale／ZeroTier 类虚拟网络
- CLAT、GRE 及其他隧道接口
- Wi-Fi Aware／P2P

所有启动路径都会检查可信局域网：开机自启、手动启动、重启与配置变更后的重启。没有可信局域网时不会启动 `smbd`。

监听范围选择“所有网络接口”时，`smbd` 会绑定全部接口，LAN Guard 的接口列表不再限制监听范围，VPN、移动数据、TUN 等接口也会接受连接。该选择在手动启动和开机自动启动时保持一致。

`AUTO_START=1` 时，开机流程会在 `sys.boot_completed` 后检查可信局域网和共享存储：条件不满足时保持等待，网络出现且共享存储解锁后自动启动。等待由 watcher 的事件循环完成，不做周期性状态轮询；事件循环另有 30 秒一次的日志大小兜底检查。服务运行期间可信局域网断开时，监听器在 3 秒后复核；`AUTO_RECONNECT=1` 时暂停 SMB 相关进程并保留低功耗 watcher，网络恢复后自动重启；`AUTO_RECONNECT=0` 时停止服务并退出，之后必须手动启动或等下一次开机。手动停止始终结束 watcher。

### 认证模式

#### Guest／匿名

不需要账号密码，适合完全可信的私人局域网。Guest 模式不应用于公共 Wi-Fi、宿舍网络、公司访客网络或其他无法控制其他用户的网络。

#### 用户名／密码

- 停用 Guest 访问。
- 用户名只允许字母、数字、点、下划线和连字符，最长 32 个字符。
- 密码经本机工具转换为 NT Hash。
- 明文密码不会写入 `config.conf`。
- Hash 保存在权限受限的 Samba passdb 文件中。

认证模式是全局设置，对所有共享生效。每个共享可以单独设置只读开关。

### 默认共享与权限

- 新安装默认共享：`InternalStorage` → `/storage/emulated/0`，读写。
- 默认认证模式：Guest／匿名。
- 所有共享统一使用全局认证模式、`force user = root`、`force group = root`、创建文件权限 `0666` 和目录权限 `0777`。
- 共享名称必须非空、全局唯一且不区分大小写；名称不能包含 `[ ] / \ : * ? " < > | %`，也不能使用 `global`。
- 共享路径必须是绝对路径，不能包含 `..` 或 Samba 替换符 `%`。
- 最多支持 32 个共享，至少保留 1 个共享。
- 删除共享只修改配置，不会删除磁盘文件。

### 内部存储路径

模块会把以下路径映射到 `/data/media/0` 对应的底层目录：

- `/sdcard/...`
- `/storage/emulated/0/...`

因此无论使用 `/sdcard` 还是 `/storage/emulated/0`，Samba 最终访问的是同一个内部存储文件系统，性能与权限处理一致。默认使用规范路径 `/storage/emulated/0`，用户仍可手动填写 `/sdcard`。旧版单共享字段会自动迁移为第 1 个共享，不覆盖已有配置。

共享路径会在启动或重启准备配置时按配置检查并创建缺失目录；不再做 SD 卡挂载探测，也不再自动识别外置存储。外置存储如需共享，请在 WebUI 中手动添加路径。

## 兼容性

- Android Root 环境
- `arm64-v8a` 设备
- 模块格式要求 Magisk `26.4.2`（`minMagisk=26402`）或兼容的模块管理器
- WebUI 使用 `ksu.exec` 或 `ap.exec` 执行 Root 命令
- WebUI 需要 Android System WebView 96+；旧 Android 设备只要系统 WebView 已更新到 96+，并且模块管理器使用系统 WebView，也可使用新页面
- 没有兼容 WebUI bridge 时，SMB 服务及命令行控制仍可使用
- Android 10～17 使用原生 Binder 多播锁；Android 9 使用 Java 回退

| Root 管理器 | 安装／服务／CLI | 模块 WebUI | 验证状态 |
|---|---|---|---|
| KernelSU | 支持 | `ksu.exec` | Android 17／OnePlus PLK110 真机验证；v1.2 已通过 KernelSU v3.3.2 原生热安装（无需重启） |
| KernelSU Next | 预期兼容 | `ksu.exec` | 未真机验证 |
| APatch | 支持 | `ap.exec` | Android 14／OnePlus 8T 验证安装、服务、CLI、原生多播锁和开机等待；WebUI 入口未实际打开验证 |
| Magisk 26.4.2+ | 格式／脚本兼容 | 管理器本身无模块 WebUI；可用 CLI／`action.sh`，或尝试 MMRL／KsuWebUI 等第三方宿主 | 未真机验证 |
| SukiSU／ReSukiSU 等 KernelSU 分支 | 预期兼容 | `ksu.exec` | 未真机验证 |

本模块不依赖 Zygisk 或 metamodule。模块安装脚本使用 Magisk 兼容的 `customize.sh`／`set_perm` 接口；APatch、KernelSU Next 和 KernelSU 分支沿用这套模块格式。通知与多播锁辅助进程使用 root 权限的 `app_process`/系统 Binder，已在 KernelSU 与 APatch 上实测；APatch 管理器已识别模块 WebUI（`web=true`），但 WebUI 页面本身尚未实际打开验证。

当前发布包只包含 ARM64 版 Samba 服务器与 RPC 程序，其他架构会在安装时中止。Samba 编译目标为 API 28（Android 9）；Android 9 使用 Java 多播锁回退。当前真机验证覆盖 Android 14（APatch）与 Android 17（KernelSU，含原生热安装、`android-smb-server` 全新安装及旧配置迁移）；其他 Android 版本、ROM 与 Root 管理器尚未逐一验证。

## 安装

1. 使用 Magisk、KernelSU、KernelSU Next、APatch 或兼容模块管理器刷入 ZIP。
2. 打开模块页面，进入 WebUI。Magisk 管理器没有原生模块 WebUI 时，可改用命令行或管理器提供的操作按钮；第三方 WebUI 宿主兼容性需单独确认。
3. 按需要设置认证模式、共享路径与共享列表。
4. 点击“启动服务”。

本模块没有 system overlay。安装程序会把新版内容同步到正式模块目录。KernelSU 安装器支持热安装时，升级后由 `hotinstall.sh` 激活；若安装器不支持或激活失败，仍需重启。

### 从旧模块 ID `smbdwebui` 升级

本版本模块 ID 已改为 `android-smb-server`。从旧 ID 更新时，新包会被安装为新的 `android-smb-server` 模块，不会自动替换或卸载旧模块，旧数据目录 `/data/adb/smbdwebui` 也不会自动迁移。

1. 先在旧模块 WebUI 导出配置备份；如果要保留原 SMB 密码，备份以下文件：
   - `/data/adb/smbdwebui/config.conf`
   - `/data/adb/smbdwebui/runtime/private/smbpasswd`
   - `/data/adb/smbdwebui/runtime/private/username.map`
   - `/data/adb/smbdwebui/runtime/private/secrets.tdb`
2. 停止并禁用旧模块 `smbdwebui`，避免两个模块同时占用端口。
3. 安装 `SMB-Server-V1.3.zip`。安装后模块列表会出现新的 `android-smb-server`，旧的 `smbdwebui` 仍然存在。
4. 停止新模块后，把上述文件复制到 `/data/adb/android-smb-server/` 对应位置，再启动新模块；也可以在新模块中先设置 SMB 密码，再在 WebUI 中导入配置备份。配置备份不包含密码哈希。
5. 确认新模块运行正常后，再卸载旧模块。旧模块的卸载脚本会删除 `/data/adb/smbdwebui`。

> 如需保留原来的 SMB 密码，推荐直接复制 `config.conf` 和 `runtime/private/` 下的 `smbpasswd`、`username.map`、`secrets.tdb`；只导入 JSON 配置备份不会恢复密码。

## 模块自动更新

本版本在 `module.prop` 中增加了 `updateJson`，指向本仓库的 [`update.json`](https://raw.githubusercontent.com/hgd100000/Android-SMB-Server-Module/main/update.json)。支持 `updateJson` 的模块管理器会读取该清单，并从 GitHub Release 下载新版本。

- 自动更新只对已经安装带 `updateJson` 的版本生效；旧版本需要手动安装一次本版本后，才能启用后续自动更新。
- 旧 ID `smbdwebui` 的更新器也会读取同一个 `update.json`；旧用户看到更新提示后，请按“安装 → 从旧模块 ID `smbdwebui` 升级”操作，不要直接把旧模块当作已被替换。
- 更新清单包含 `version`、`versionCode`、`zipUrl` 与 `changelog`；`zipUrl` 指向对应 Release 的安装包，`changelog` 指向该版本的更新日志。
- 发布新版本时，需要同步递增 `module.prop` 的 `version`/`versionCode`、更新仓库根目录 `update.json`，并创建对应 GitHub Release，上传 ZIP 与只包含当前版本的 `changelog.md`（由 `scripts/package_module.py` 从完整 [CHANGELOG.md](https://github.com/hgd100000/Android-SMB-Server-Module/blob/main/CHANGELOG.md) 提取并生成 `dist/changelog.md`）；完整历史保留在仓库根目录 `CHANGELOG.md`。ZIP 文件按 `SMB-Server-V{版本}.zip` 命名（如 `v0.5` → `SMB-Server-V0.5.zip`）。ZIP SHA256 写入 Release 说明，不再上传独立 `.sha256` 附件（历史 `v0.4` 资产保持原样）。

## 首次设置

默认值：

```ini
AUTO_START=0
AUTO_RECONNECT=0
ENABLED=0
NOTIFY_ENABLED=0
MIN_PROTOCOL=SMB2_02
MAX_PROTOCOL=SMB3
BIND_INTERFACES=1
INTERFACES_AUTO=1
EXTRA_INTERFACES=
PORT=445
NETBIOS_NAME=ANDROIDSMB
WORKGROUP=WORKGROUP
WSD_ENABLED=1
NETBIOS_ENABLED=0
DEVICE_NAME_SYNC=0
AUTH_MODE=guest
SMB_USERNAME=speedbackup
SHARE_COUNT=1
SHARE_1_NAME=InternalStorage
SHARE_1_PATH=/storage/emulated/0
SHARE_1_READ_ONLY=0
SHARE_1_ENABLED=1
```

`NETBIOS_NAME` 是保留的旧配置键，现在用于 WSD/设备名称；启用 `nmbd` 时也作为 NetBIOS 名称，此时最多 15 个字符。

建议首次使用时：

1. 将默认共享路径改成实际需要访问的目录，或在 WebUI 中手动添加其他共享。
2. Windows 或多用户局域网环境优先改用账号密码模式。
3. 保持“监听范围”为“仅可信局域网”。
4. 最低协议保持 `SMB2_02` 或更高。
5. 确认 WebUI 显示的 SMB 地址后再从客户端连接。

## 连接方式

默认共享名为 `InternalStorage`。假设 WebUI 显示：

```text
smb://192.168.1.100/InternalStorage/
```

### Windows

在文件资源管理器地址栏输入：

```text
\\192.168.1.100\InternalStorage
```

### Android、macOS 或 Linux

在支持 SMB 的文件管理器中输入：

```text
smb://192.168.1.100/InternalStorage/
```

账号密码模式请使用 WebUI 内设置的 SMB 用户名和密码。Windows 连接建议使用账号密码模式。

### MT 管理器

在 MT 的“新增网络存储 → SMB”中填入手机当前的局域网地址与端口 `445`。Guest 模式下留空域名、用户名和密码；账号密码模式则使用 WebUI 设置的 SMB 账号和密码。MT 账号／VIP 登录与 SMB 服务器账号密码是两套不同的认证。

已实测 MT 2.26.9 由另一台 Android 手机匿名连接，成功列出共享、浏览目录并打开测试文本文件。该验证不涵盖 MT 的账号密码模式、写入、大文件传输或其他 MT 版本。遇到问题时请提供 MT 版本、完整错误画面、登录模式与模块诊断资料。

## WebUI 设置

WebUI 使用底部四栏：

- **状态**：服务状态、启动／停止／重启、共享列表与已启用数量、认证、监听范围与接口列表；用户名和接口列表中的 IP 默认隐藏，点击卡片标题右侧的总控眼睛可统一显示或隐藏；接口列表显示接口名称，横排放不下时逐行显示，标题栏右侧提供接口刷新；每个已启用共享均提供 SMB 与 Windows 地址复制选项，复制弹窗优先显示设备名地址，IP 地址列在下方；账号密码模式缺少密码时显示设置提示；
- **设置**：认证、共享列表、开机自动启动、网络恢复自动重连、系统通知；
- **高级**：最低／最高协议、端口、网络发现与设备名称（WSD 设备名称、Workgroup、WSD／NetBIOS、设备名称同步）、网络访问（仅局域网／所有网络接口／自定义接口）；
- **更多**：关于、外观与语言、配置备份与恢复、维护（模块日志、运行状态、`smb.conf` 只读弹窗，以及诊断信息）。

主题默认跟随系统，只在浅色和深色之间切换；关闭“跟随系统”后可手动选择浅色、深色或 OLED 黑。WebUI 需要 Android System WebView 96+；如果页面无法打开，会显示更新提示，`action.sh`、CLI 与配置文件仍可使用。

“更多 → 配置备份与恢复”可将当前配置以带 `format`、`version` 和 `exportedAt` 字段的 JSON 复制到剪贴板，恢复时支持粘贴或从剪贴板读取；导入前会校验格式、必填项、布尔值、协议范围、端口和共享编号。备份不包含 SMB 密码哈希，换设备恢复后需要重新设置密码。面板同时显示实际配置文件路径（默认 `/data/adb/android-smb-server/config.conf`），可复制路径后直接备份该文件。

顶部右侧的状态胶囊同时是服务总开关：运行或等待中点击会停止服务，已停止时点击会启动服务。

### 共享设置

WebUI 的“共享设置”使用共享列表管理，可以：

- 添加共享：填写共享名称与路径，选择是否只读；
- 编辑共享：修改名称、路径、只读开关或启用开关；
- 停用共享：保留配置但不写入 `smb.conf`，需要时再打开；关闭所有共享时服务仍可运行，但不会暴露任何共享；
- 删除共享：只删除配置，不删除磁盘文件；
- 至少保留 1 个共享，最多 32 个；
- 服务运行时修改共享会重新生成 `smb.conf` 并重启服务。

默认共享是 `InternalStorage` → `/storage/emulated/0`。新添加共享的只读开关默认关闭，读写权限由各共享自己的只读开关决定。全局认证模式、用户名和密码对所有共享生效。

### 开机自启动

`AUTO_START=1` 时，`service.sh` 会调用原生 `boot`，在开机完成后检查可信局域网和共享存储：

- 有可信局域网且共享存储已可用：执行正常启动流程，并拉起唯一的原生监听器；
- 没有可信局域网，或共享存储尚未解锁：保持等待；网络出现且共享存储可用后自动启动；
- 当前开机已由 `AUTO_START=1` 拉起 watcher 时，运行中关闭 `AUTO_START` 不影响本次开机等待，只在下次开机不再拉起；
- `AUTO_RECONNECT=1` 时断网暂停 SMB 进程并等待网络恢复；`AUTO_RECONNECT=0` 时断网 3 秒后停止服务并退出监听器；
- 手动停止始终结束等待并终止 watcher。

### 网络恢复自动重连

`AUTO_RECONNECT` 默认关闭。开启后：

- 断网 3 秒复核后终止 smbd、RPC、WSD、nmbd 和多播锁；
- 保持 `ENABLED=1`，保留低功耗 watcher；
- 可信网络恢复后检查存储与认证并重新启动 SMB；
- 等待期间只保留网络与配置监听，媒体扫描和 FUSE 监听仅在 SMB 服务运行时启动；
- `AUTO_RECONNECT=1` 时无网络手动启动会写入 `ENABLED=1` 并等待，网络恢复后启动；
- 手动停止始终写入 `ENABLED=0` 并终止 watcher；
- 运行中关闭 `AUTO_RECONNECT` 不会立即停止当前 SMB，下一次断网才按关闭状态处理；若已经在等待网络则立即结束等待并停止 watcher；等待存储解锁或密码时保持等待。

### 协议与接口

| 设置 | 说明 |
|---|---|
| 最低／最高 SMB 协议 | 支持 SMB2_02 至 SMB3_11 |
| Port | 默认 TCP 445 |
| 自动加入可信局域网 IPv4 | 从可信 LAN 接口读取当前 IPv4／CIDR 并加入接口列表 |
| 监听范围 | 仅可信局域网：将 `smbd` 限制在生成的 interfaces 列表；所有网络接口：监听全部接口（含 VPN、移动数据、TUN） |
| 额外接口 / 当前 IP | 指定当前可信 LAN 的接口名称或手机当前 IPv4；使用内核回报的实际 CIDR，忽略不存在的地址 |
| WSD 设备名称 | 用于 WSD 发现和设备名称；旧配置键为 `NETBIOS_NAME` |
| Workgroup | SMB Workgroup 名称 |
| Windows 网络发现（WSD） | 启用 wsdd2，使 Windows 10/11 能在“网络”中发现设备 |
| 启用 NetBIOS 名称服务（nmbd） | 默认关闭；启用后启动 nmbd 提供 NetBIOS 名称解析，不启用 SMB1；名称限 15 个字符 |
| 同步系统设备名称（DHCP） | 默认关闭；仅自定义 WSD 名称时同步系统设备名称 |

不接受 `0.0.0.0/0` 作为额外绑定；填入手机地址但掩码不匹配时，会使用当前实际掩码。没有可绑定的可信局域网时，不会只靠短暂出现的 PID 回报启动成功。

`interfaces` 列表始终包含 `127.0.0.1/8`（loopback），用于保留本机 SMB 访问。监听范围由 `BIND_INTERFACES` 唯一决定：`1` 生成 `bind interfaces only = yes`，`0` 生成 `bind interfaces only = no` 并监听全部接口；开机自动启动不会再覆盖这个选择。运行中修改 `AUTO_START` 只影响下次开机。

选择“所有网络接口”后，LAN Guard 仍然只把可信局域网接口放进 `interfaces` 列表，但 `bind interfaces only = no` 会让 `smbd` 绑定所有网络接口，因此 **VPN、TUN、WireGuard、移动数据等非 LAN 接口不会被跳过**。如果只想在可信局域网提供服务，应保持“仅可信局域网”。

接口列表由回环地址、自动加入项和额外项组成；监听范围只决定 `smbd` 是否只绑定这个列表，额外项本身不会单独控制绑定。额外项中的每个空格分隔词都是独立匹配项，不是“接口 + 网段”配对：例如 `wlan0 eth0` 或 `192.168.1.5/24 10.0.0.2/24`。请填写当前接口的 IPv4，不要填写 `192.168.1.0/24` 这类网段地址；CIDR 前缀只用于匹配当前接口，不会新增网络路由或客户端网段。多个项目前必须用**空格**分隔；后端配置校验会拒绝换行、制表符、逗号等字符，因此界面保持单行输入。

接口绑定卡片右上角的 `?` 会打开完整的填写说明；卡片外部只保留自动加入、额外接口和监听范围的基本说明。

关闭“自动加入可信局域网 IPv4”、留空“额外接口 / 当前 IP”并同时选择“仅可信局域网”时，将没有可绑定的局域网接口，SMB 会启动失败；高级设置页会对此组合显示警告。

WebUI 设置会实时保存。服务运行中修改共享、共享名称或路径时，会触发重启；其他需要重启的设置也会自动应用。通知总开关只影响通知，不会触发 SMB 重启。

## Windows 网络发现（WSD）

内置 `wsdd2`；WebUI 的“高级 → 网络发现与设备名称”中 `WSD_ENABLED` 默认开启，Windows 10/11 可在“网络”中发现本机。

- 使用 `NETBIOS_NAME` 作为设备名、`WORKGROUP` 作为组名；WSD 使用 UDP/TCP 3702，并同时提供 LLMNR（UDP/TCP 5355）。
- 为每个当前可信局域网接口分别启动 `wsdd2`；接口出现或消失时只重启对应接口的实例。Windows 端需开启网络发现并使用专用网络。
- 服务运行且 WSD 开启时会持有 Wi‑Fi 多播锁，停止或关闭后释放；可能略微增加耗电。无法发现时可使用 `\\<手机IP>\InternalStorage`。

## NetBIOS 名称服务（nmbd）

WebUI 的“高级 → 网络发现与设备名称”中提供“启用 NetBIOS 名称服务（nmbd）”开关，配置项为 `NETBIOS_ENABLED`，默认关闭。启用后，模块启动 `nmbd` 并使用当前 `NETBIOS_NAME` 提供 NetBIOS 名称解析；该名称最多 15 个 ASCII 字母、数字或连字符，不能以连字符开头或结尾。

- 仅启用时生成 `disable netbios = no`，并随 SMB 服务启停 `nmbd`；关闭后恢复为 `disable netbios = yes`。
- 保持当前 SMB 最低协议和端口配置，不启用 SMB1。
- WSD 与 `nmbd` 可同时开启；WSD 继续负责 Windows 网络发现。`nmbd` 主要提供传统 NetBIOS 名称解析和旧式 SMB 浏览，macOS Finder 等基于 Bonjour 的发现不在本功能的保证范围内。

## 同步系统设备名称（DHCP）

WebUI 的“高级 → 网络发现与设备名称”中提供“同步系统设备名称（DHCP）”开关，默认关闭。开启后，只有 WSD 设备名称不是默认值 `ANDROIDSMB` 时才会修改系统设备名称。

- 写入 `Settings.System.key_device_major_name`、`Settings.Secure.bluetooth_name`、`Settings.Global.revise_device_name`、`global device_name`、`ro.vendor.oplus.market.enname` 和 `net.hostname`；不存在的项只报错，不中止其他写入。
- 联想 ZUI 的“关于平板电脑 → 本机名称”读取 `Settings.System.key_device_major_name`，只写 `global device_name` 不会更新设置页面显示。
- 开机完成并等 Settings 就绪后同步一次；修改 WSD 名称或打开开关时立即同步。
- 修改后需重连一次 Wi‑Fi，DHCP 才会刷新；关闭开关不会恢复已改名称。
- WSD 名称限 1～63 位 ASCII 字母、数字或连字符，且不能以连字符开头或结尾。

## Windows 目录刷新

生成的 `smb.conf` 会启用：

```ini
change notify = yes
kernel change notify = yes
smb3 directory leases = no
```

这组设置用于让 Windows 更快看到 Android 本机程序创建、删除或重命名的文件，同时避免 SMB3 目录租约长时间缓存旧目录列表。

## 命令行控制

模块控制入口：

```sh
su
MODDIR=/data/adb/modules/android-smb-server
```

常用命令：

```sh
sh "$MODDIR/control.sh" start
sh "$MODDIR/control.sh" stop
sh "$MODDIR/control.sh" restart
sh "$MODDIR/control.sh" status_text
sh "$MODDIR/control.sh" log
sh "$MODDIR/control.sh" conf
sh "$MODDIR/control.sh" diagnose
```

完整命令：

```text
start
stop
restart
status
status_text
get_config
set_config
save_restart
set_password_hex
log
diagnose
conf
interface_key
trusted_lan
suspend_network
is_running
refresh_card
watch
boot
device-name-boot
device-name-sync
watch-stop
selfcheck
logs-prepare
retire-legacy
propwait
```

示例：

```sh
sh "$MODDIR/control.sh" set_config \
  AUTO_START=0 \
  AUTH_MODE=guest
```

在服务运行时修改共享，建议使用 `save_restart`：

```sh
sh "$MODDIR/control.sh" save_restart \
  SHARE_COUNT=2 \
  SHARE_1_NAME=InternalStorage \
  SHARE_1_PATH=/storage/emulated/0 \
  SHARE_1_READ_ONLY=0 \
  SHARE_1_ENABLED=1 \
  SHARE_2_NAME=Download \
  SHARE_2_PATH=/storage/emulated/0/Download \
  SHARE_2_READ_ONLY=1 \
  SHARE_2_ENABLED=0
```

`SHARE_COUNT` 与 `SHARE_n_NAME`、`SHARE_n_PATH`、`SHARE_n_READ_ONLY`、`SHARE_n_ENABLED` 是新的多共享配置字段。`SHARE_n_ENABLED` 缺省为 `1`，兼容旧配置；设为 `0` 时共享不写入 `smb.conf`，也不参与存储就绪等待和目录监听。旧的 `SHARE_PATH`、`SHARE_NAME`、`READ_ONLY` 仍被接受，作为第 1 个共享的兼容别名；`get_config` 也会返回这些兼容字段。

不建议直接使用 `set_password_hex`。一般用户应通过 WebUI 设置密码，避免手动编码错误。`suspend_network` 为兼容命令，当前等同于完整停止。`boot` 用于开机流程，由 `service.sh` 调用。

## 配置与数据位置

| 路径 | 用途 |
|---|---|
| `/data/adb/modules/android-smb-server` | 模块程序及 WebUI |
| `/data/adb/android-smb-server/config.conf` | 非机密用户配置 |
| `/data/adb/android-smb-server/runtime/smb.conf` | 运行时生成的 Samba 配置 |
| `/data/adb/android-smb-server/runtime/log` | 模块与 Samba 日志 |
| `/data/adb/android-smb-server/runtime/private` | Samba passdb 与用户映射 |
| `/data/adb/android-smb-server/runtime/run` | PID 与运行时数据 |
| `/data/adb/android-smb-server/runtime/tmp` | 模块专用临时目录，权限 0700 |

升级时会保留 `config.conf`。解除安装时会先停止服务与监听器，清除模块通知与通知频道（若开启过通知），然后删除整个 `/data/adb/android-smb-server`（包含配置、SMB 密码哈希、Samba passdb、日志与运行时状态）。重新安装会从默认配置开始；如需保留配置，请在卸载前自行备份。通知频道删除优先以 system UID 执行；如果当前 Root 管理器不支持该降权调用，会退化为仅取消当前通知，频道可能仍需在系统通知设置中手动清理。

## 日志与诊断

WebUI 的“更多 → 维护”中，点击“模块日志”“运行状态”“smb.conf”或“诊断信息”会打开只读弹窗，支持复制和关闭；诊断信息展示 PID、Samba／smbctl 版本、协议范围、网络访问模式、当前局域网接口、网络变化监测模式、WSD／NetBIOS 运行状态、WSD 接口和密码状态，并支持复制原始状态信息。

日志只保留本次开机期间的内容；手机重启后会自动清除，不再保留跨重启的历史归档。

`module.log` 超过 1 MiB 时轮转到 `module.log.1`；其他运行日志和诊断文件单文件超过 1 MiB 时自动截断，避免异常输出写满数据分区。watcher 在事件循环中每 30 秒做一次日志上限兜底检查；每次生成诊断报告前只保留当前开机的最近 5 份 `diagnose_*.log`。媒体扫描的 `am broadcast` 子进程有 30 秒超时，超时只记录一行失败日志并继续处理后续事件。

命令行生成完整诊断报告：

```sh
su
/data/adb/modules/android-smb-server/diagnose.sh
```

诊断内容包括：

- 模块版本
- `smbd` 与 Rust `smbctl` 版本
- 当前设置，但不输出密码
- 网络访问模式、当前局域网接口与 LAN 判定
- 网络变化监测模式及 WSD 当前运行的接口
- 最近的模块日志与 Samba 日志

汇报问题时请一并提供诊断文件，并先确认其中不包含不希望公开的设备名称、路径、IP 地址或其他环境信息。

### 启动检查与事件恢复

- 启动时确认必要服务器与 RPC 程序可执行，并检查设置端口的 LISTEN socket inode 确实由本模块 `smbd` 持有。
- 启动等待通过 inotify 事件与一次性 5 秒期限驱动；停止时通过 pidfd 发送信号并等待进程退出。
- 启停、设置与认证操作共用 flock；监听器使用非阻塞 `watch.lock` 保证单实例。设置使用同目录临时文件、fsync 与 rename 保存。
- 启动、停止、通知发送和监听器终止都有超时；进程退出后内核会释放 `flock`。控制锁本身是阻塞互斥，当前持锁路径中没有无超时的外部等待；停止/重启时可能短暂排队，但未发现模块内永久自锁。
- 监听器接收 rtnetlink、inotify、CE 属性与 master pidfd 事件；服务运行中遇到配置变更或 `smbd` 崩溃时继续按原有重试策略恢复。
- 监听器按 `AUTO_START` 和 `AUTO_RECONNECT` 的状态存活；开启自动重连时断网保留低功耗等待，手动停止始终终止监听器。
- 异常记录写入 `module.log`；Samba 标准输出与错误输出保留在 `runtime/log`。
- FUSE 修复启动时通过 `statfs` 检测 `/storage/emulated/0` 的挂载类型；非 FUSE 挂载（例如旧版 Android 的 sdcardfs）只记录一行“跳过”，不执行 FUSE rename/unlink 逻辑。
- 停止服务时会通过 pidfd 发送 SIGTERM，超时后发送 SIGKILL 并等待退出；覆盖 `smbd`、`nmbd`、`samba-dcerpcd`、`rpcd_classic`、`rpcd_lsad`、`rpcd_winreg`、`wsdd2`、原生/Java WSD 多播锁辅助进程和监听器，并清理已退出 Samba worker 遗留的 `runtime/private/msg.sock` 与 `runtime/ncalrpc/np` socket 文件。主界面的“停止 SMB 服务”和“更多 → 维护”的“停止全部相关服务”执行同一完整流程；一次性通知辅助进程会在停止命令返回前完成或超时回收，不常驻。
- 系统通知默认关闭；开启后启动成功显示“SMB Server／正在运行”，断网等待显示“已暂停，等待可信网络”，手动停止显示“已停止”。每次发送都启动一次性 `app_process`，直接调用现有通知 Dex，使用独立会话并迁入根 cgroup，最多等待 3 秒，超时则回收，无常驻通知服务。
- 关闭通知开关后不再发送新通知；已经显示的通知无法由现有 Dex 撤回，需要用户手动划掉。通知正文使用简体，标题为 `SMB Server`；通知渠道名为英文 `SMB Server`。
- 没有常驻定时巡检。Samba 自身的连接与协议计时器仍可能使用 CPU／网络，不宣称整个服务零功耗。

## 运行架构

```text
WebUI / action.sh → control.sh → bin/smbctl
  设置解析、JSON、进程与 socket 查询、原子保存、序列化启停

service.sh → bin/smbctl boot
  开机完成 → AUTO_START 与网络/存储检查
             → 条件不满足：等待网络/存储解锁
             → 条件满足：正常启动（smbd + 原生监听器）

control.sh start / restart / save_restart
  → 正常启动 smbd
  → 原生监听器仅在服务启动成功后拉起

smbctl watch（原生单进程监听器）
  → rtnetlink + inotify + pidfd + CE 属性事件
  → 断网 3 秒复核
  → AUTO_RECONNECT=1：停止 SMB 进程、保留低功耗 watcher、等待网络
  → AUTO_RECONNECT=0：停止服务、写 ENABLED=0、退出

smbd → samba-dcerpcd → rpcd_classic / rpcd_lsad / rpcd_winreg
```

启动的服务进程与监听器会通过 `setsid` 建立独立会话，并尝试迁入根 cgroup，以脱离 KernelSU、APatch 或 Magisk 管理器的进程组。

## 模块文件

```text
META-INF/                         安装入口
action.sh                        模块管理器动作按钮
control.sh                        Rust 命令行兼容入口
customize.sh                     安装及热更新流程
hotinstall.sh                    KernelSU 原生热安装后的激活与验证
service.sh                       开机 boot 入口
network_watch.sh                 Rust 监听器兼容入口
diagnose.sh                      一键诊断
uninstall.sh                     卸载清理
module.prop                      模块信息
sha256sum.txt                    发布包内文件哈希
bin/smbd                         Samba 服务器
bin/nmbd                         NetBIOS 名称/浏览服务（可选）
bin/samba-dcerpcd                RPC 服务调度
bin/rpcd_classic                 共享枚举等传统 RPC 服务
bin/rpcd_lsad                    LSA／SAMR 等 RPC 服务
bin/rpcd_winreg                  远程注册表 RPC 服务
bin/smbctl                       Rust 管理核心及事件监听器
bin/smbnotify.dex                系统通知发送 Dex
bin/wsdd2                        WSD/LLMNR 发现守护进程
bin/smbwsdlock                   原生 Wi‑Fi 多播锁辅助进程（Android 10+）
bin/smbwsdlock.dex               Wi‑Fi 多播锁 Java 回退 Dex（Android 9）
webroot/                         WebUI
webroot/runtime-config.js        安装时写入当前模块目录和数据目录
webui/                           WebUI 源码（Svelte 5 + Vite + TypeScript）
```

`sha256sum.txt` 供人工或发布流程核对文件，目前安装脚本不会强制校验整包哈希。

## 开发构建

完整的环境准备、环境变量和逐步构建命令见 [BUILDING.md](BUILDING.md)。

- WebUI 源码在 `webui/`，构建产物写入 `webroot/`，不要手工编辑 `webroot/`。目标固定为 WebView 96（Chrome 96），不生成旧 WebView 兼容包；`webroot/index.html` 带有旧 WebView 更新提示。
- Samba 构建使用 NDK r30 / API 28。当前版本使用 Samba 4.25.4、GnuTLS 3.8.14、Nettle 4.0、Libtasn1 4.21.0、GMP 6.3.0；模块只打包 `smbd`、`nmbd`、`samba-dcerpcd`、`rpcd_classic`、`rpcd_lsad` 和 `rpcd_winreg`，测试用 `smbclient` 不打包。
- 重新打包输出到 `dist/SMB-Server-V{当前版本}.zip` 及对应 `.sha256`，并生成 `dist/changelog.md`；ZIP 中的 `sha256sum.txt` 会重新生成并校验每个运行时文件。完整历史保留在 [CHANGELOG.md](CHANGELOG.md)；只生成当前版本发布日志可使用 `python scripts/package_module.py --changelog-only`。

## 许可与第三方组件

本项目基于 GPLv3 的原上游项目。除第三方组件和文件内另有许可声明外，项目代码按 GPLv3 提供，见 [LICENSE](LICENSE)；上游 `native/smbctl/Cargo.toml` 保留 `GPL-3.0-or-later` 声明。Samba 使用 GPLv3-or-later／LGPLv3-or-later，具体适用条款以各组件为准。

分发编译后的 Samba 二进制时，应一并提供其对应源码、修改内容和构建方式。第三方组件、许可证和源码位置见 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) 与 [licenses/README.md](licenses/README.md)。源码仓库：https://github.com/hgd100000/Android-SMB-Server-Module。

## 问题反馈

Issue 请至少提供：

- 设备型号
- Android 版本
- Root／模块管理器及版本
- 模块版本
- 使用的认证模式
- 网络类型
- 问题复现步骤
- `diagnose.sh` 生成的诊断资料

## 贡献者

- **Neet**：项目作者与维护者。
- **DeepSeek（AI 编程助手）**：参与 Rust 管理核心、WebUI、通知组件、构建打包与文档核对。
