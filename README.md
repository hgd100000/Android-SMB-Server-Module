# Android-SMB-Server-Module

在已获取 Root 权限的 Android 设备上运行 Samba `smbd`，通过 445 端口提供 SMB 服务，并使用模块 WebUI 管理共享、认证、协议、网络接口与日志。

- 当前版本：`v0.8`
- versionCode：`65`
- Rust 管理核心：`0.8.0`
- 作者：Neet
- 上游项目：`YAWAsau/Android-_SMB_For_KSU`
- 架构：`arm64-v8a`
- Samba：`4.25.3`
- Samba 六个服务 ELF（`smbd`、`nmbd` 与四个 RPC 辅助程序）已使用 NDK r30、API 28 重建

> **安全警告**：当前默认配置使用 Guest 匿名认证，并把整个内部存储 `/storage/emulated/0` 以读写方式共享。任何能访问手机局域网 IP 和 TCP 445 端口的设备，都可以读取、修改或删除内部存储中的文件。建议立即改用账号密码模式，并按需缩小共享范围。不要把 TCP 445 直接暴露到互联网。

## 免责声明与隐私

- 本项目按“现状”提供，不作任何明示或暗示的保证，使用风险自负。
- 模块以 root 权限运行。Guest 认证、共享根目录或 `/data` 等配置可能暴露或破坏设备数据；请自行使用强密码、限制共享范围与局域网访问，不要将 SMB 服务暴露到公网。
- 请自行备份重要数据。FUSE、MediaStore、批量删除、第三方应用或并发操作可能造成文件属性、媒体库或数据异常，维护者不承担因此产生的数据丢失或设备损坏责任。
- 模块不内置远程遥测；WSD/NetBIOS 会按配置在局域网广播设备信息，日志与诊断文件可能包含路径、IP、设备名等本地信息，分享前请自行检查并脱敏。
- 第三方 Root 管理器、ROM、系统升级及 SMB 客户端的兼容性和行为不在保证范围内；请遵守当地法律法规并自行评估使用场景。

## 维护说明

作者没有编程基础，目前对 GitHub 还不太会用，暂时没有能力做更进一步的维护或功能开发，但会慢慢学习，尽量保持现有功能可用。本项目基于原作者 YAWAsau 的作品；本 fork 的后续代码、构建、发布与文档更新均由 AI 编程助手 DeepSeek 完成，作者主要负责提出需求和确认结果。如果遇到问题，欢迎通过 Issue 反馈；受个人能力所限，回复和处理可能较慢，也欢迎熟悉相关技术的朋友指正。

## v0.8（2026-12-16）主要改动

- 修复 Android 17 下经 SMB 写入根目录后，`/storage/emulated/0` 显示 0 字节的问题：watcher 在根目录文件关闭后用硬链接加 FUSE 原子替换刷新属性；服务启动时会扫描并修复已经存在的错误文件。
- 修复 SMB 删除文件后 FUSE 仍显示旧文件、MediaStore 仍有旧记录的问题：删除事件会清除 FUSE ghost，并触发被删除媒体路径的扫描。
- 共享的实际数据写入路径仍为底层 `/data/media/0`，不把整个共享切到 FUSE。
- 新增内部存储媒体库自动扫描：监听非 Android、非隐藏目录中的音频、视频、图片、PDF 文件，批量触发 MediaStore 扫描；根目录媒体文件也支持新文件扫描。跳过 `.thumbnails` 等 MediaProvider 隐藏目录，避免扫描器自触发。
- 共享设置新增逐共享启用开关；关闭的共享保留配置但不写入 `smb.conf`，关闭所有共享时服务仍可运行但不暴露共享。
- FUSE 修复增加挂载类型检测，仅对 FUSE 挂载执行；旧版 Android 的 sdcardfs 等非 FUSE 挂载只记录一行跳过。
- 日志只保留本次开机期间，重启自动清除并移除历史归档；运行日志单文件超过 1 MiB 自动截断，媒体扫描 `am` 调用有 30 秒超时。
- 在 PLK110（Android 17）和 8T（Android 14）完成主要场景验证，Rust 单元测试 26 项通过。
- 模块版本 `v0.8`（`versionCode 65`），Rust 管理核心 `0.8.0`。

## v0.7（2026-12-15）主要改动

- Samba 更新至 `4.25.3`，包含 SMB 会话重新认证与 SMB3 签名相关安全修复；AES-128-GMAC 签名被移除，默认使用 AES-128-CMAC 和 HMAC-SHA256。
- 重新加入可选 `nmbd`，WebUI 增加“启用 NetBIOS 名称服务（nmbd）”开关，`NETBIOS_ENABLED` 默认关闭。
- 启用时按服务生命周期启停 `nmbd`，生成了 `disable netbios = no`；保持现有最低 SMB 协议与端口设置，不启用 SMB1。
- NetBIOS 名称最多 15 个字符；仅启用 NetBIOS 时执行该限制。
- 安装结束提示在模块管理器暂时无法打开 WebUI 时可能需要重启一次，并移除旧的“无需重启”和“通用重启提示”文案。
- 在 OnePlus 8T（ColorOS 14／APatch）验证 nmbd 启停、Windows NBNS 查询、SMB2/3 访问和 16 字符名称限制。
- 模块版本 `v0.7`（`versionCode 64`），Rust 管理核心 `0.7.0`。

## v0.6（2026-12-15）主要改动

- 新增 WebUI 开关“同步系统设备名称（DHCP）”，默认关闭；仅自定义 WSD 名称时生效，默认名称 `ANDROIDSMB` 不修改。
- 开机及修改 WSD 名称／打开开关时同步系统设置名称、`global device_name`、`ro.vendor.oplus.market.enname` 和 `net.hostname`；单项失败不中止。
- 开机同步等待系统启动与 Settings 就绪；WebUI 修改后提示重连 Wi‑Fi。
- 模块版本 `v0.6`（`versionCode 63`），Rust 管理核心 `0.6.0`。

## v0.5（2026-12-15）主要改动

- 新增 Windows 网络发现（WSD）：内置 `wsdd2`，WebUI 增加 `WSD_ENABLED` 开关；WSD 设备名称沿用兼容键 `NETBIOS_NAME`。
- Android 10～17 使用原生 `smbwsdlock` Binder 辅助进程持有 Wi‑Fi `MulticastLock`（实测 PSS 约 0.9 MB）；Android 9 或原生启动失败时回退到 `smbwsdlock.dex`。
- 开机自启支持等待模式：刚开机没有可信局域网或共享存储尚未解锁时保持等待，网络出现且存储解锁后自动启动；等待期间关闭 `AUTO_START` 或手动停止会取消。
- 在 KernelSU（Android 17）与 APatch（Android 14）上完成真机验证；APatch 管理器的 WebUI 入口尚未实际打开验证。
- 修复安装和热更新时 `bin/wsdd2` 未设置可执行权限，导致服务启动检查失败的问题。
- 卸载改为清理全部模块数据（含配置、密码哈希、Samba 运行时与日志），并清除模块通知/通知频道。
- 修正 WebUI 中“强制停止 smbd”的不准确文案；补充 Wi‑Fi 多播锁对系统设置和耗电影响的说明。
- 清理旧版停用的 `notify.sh`、被注释掉的旧启动/监听逻辑及失效注释；打包不再包含该脚本，运行时通知仍由 `smbctl` 直接调用 Dex。
- 补齐第三方组件通知、许可证文件和源码说明；仓库级许可以 GPLv3 表述。
- 项目/GitHub 仓库改为 `Android-SMB-Server-Module`；后续 ZIP 使用 `SMB-Server-V{版本}.zip` 命名。

## v0.4 主要改动

本版本基于原作者 YAWAsau 的 `Android-_SMB_For_KSU` v0.3.17 继续开发，合并了此前开发阶段与 v0.4 的全部改动；此前没有单独发布中间版本。完整记录见 [CHANGELOG.md](https://github.com/hgd100000/Android-SMB-Server-Module/blob/main/CHANGELOG.md)。

### 共享与 WebUI

- 支持在 WebUI 中维护多个共享（最多 32 个）：添加、删除，并逐个配置共享名称、路径和只读状态。
- 默认共享改为内置存储：名称 `InternalStorage`，路径 `/storage/emulated/0`，默认读写。
- 删除 SD 卡自动探测逻辑，不再自动追加 `[SDCard]` 共享。
- 旧版单共享字段保留为第 1 个共享的兼容别名，自动迁移，不覆盖已有配置。
- 管理核心、默认卡片文案、WebUI 默认语言与 README 使用简体中文；`zh-Hant` 和英文仍可在 WebUI 中选择。
- 修复 WebUI 修改配置触发重启时偶尔显示“已停止”的竞态；状态查询现在与启停/重启使用同一控制锁。
- 通知开关切换不再触发 SMB 服务重启。

### 启停、网络与进程

- `AUTO_START` 开机自启动开关恢复显示并生效（v0.5 起支持等待网络与解锁，见“开机自启动”）。
- 断网后 3 秒检查一次；确认仍无可信局域网时，停止 Samba 与 RPC 辅助进程、刷新卡片，并让监听器退出。之后重新联网不会自动启动。
- Rust 管理核心启动的 `smbd` 与监听器使用独立会话，并迁入根 cgroup，避免管理器多任务卡片被划掉时被连带杀死。
- 生成配置时 `interfaces` 始终包含 `127.0.0.1/8`（loopback）；`BIND_INTERFACES=1` 或 `AUTO_START=1` 时使用 `bind interfaces only = yes`。

### 通知与模块更新

- 系统通知改为可选总开关，默认关闭：开启后仅保留一条 `SMB Server` 通知，启动后显示“正在运行”，停止后更新为“已停止”；通知进程使用独立会话和根 cgroup，超时回收，不常驻。
- 通知渠道名改为英文 `SMB Server`，渠道说明与兜底标题同步改为英文。
- 更新已有模块时保留更新前的模块卡片描述；更新前服务未运行时不再在安装结束立即刷新卡片，服务下次启动/重启后再写入当前状态。默认包描述移除固定的“模式：Guest匿名”。

### 版本与构建

- 模块版本为 `v0.4`（`versionCode 61`），Rust 管理核心为 `0.4.0`。
- 通知 Dex 使用便携 JDK 17 与 Android SDK platform 36／build-tools 36.0.0 重新编译；五个 Samba ELF 复用原有预编译产物，没有重新编译 Samba。
- GitHub 仓库在 v0.4 时更名为 `Android-SMB-Server-For-KernelSU`；v0.5 起改为 `Android-SMB-Server-Module`。About 描述、README 与更新日志统一为简体中文。
- 新增模块自动更新支持：`module.prop` 增加 `updateJson`，仓库根目录增加 `update.json`，指向本仓库的 GitHub Release。

## NTLM 兼容性与安全范围

本版仍为 standalone Samba 与本地 passdb。账号密码模式只允许 NTLMv2，禁用 LanMan。认证使用 RustCrypto MD4 计算 Samba 所需的 NT Hash，已有账号数据无需转换。NTLMv2 已被微软弃用，改用 Rust 计算哈希不会消除 NTLM 协议本身的风险。本版不支持 Kerberos。

参考：[微软 NTLM 淘汰方向](https://www.microsoft.com/en-us/msrc/blog/2024/12/mitigating-ntlm-relay-attacks-by-default)、[Samba ntlm auth](https://www.samba.org/samba/docs/current/man-html/smb.conf.5.html#NTLMAUTH)、[NTOWF 格式](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-nlmp/464551a8-9fc4-428e-b3d3-bc5bfb2e73a5)。

## 功能

- 内置 Samba 4.25.3 `smbd`、`nmbd` 与四个 RPC 辅助程序。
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
- 监听器随手动启动或开机自启流程按需拉起；断网 3 秒复核后停止服务并退出。
- 断网退出后不会因重新联网而自动启动。
- 进程脱离管理器 cgroup，划掉管理器多任务卡片不会连带杀死 SMB 服务。
- 启动时确认服务进程实际持有监听 socket。
- Windows 目录变更即时通知。
- 系统状态通知默认关闭；开启后仅有一条运行／停止状态通知，可随时划掉。
- 支持简体中文、繁体中文与英文 WebUI，默认简体中文。
- 模块卡片随服务启停、网络变化与卡片刷新操作更新服务状态、首个共享的 SMB 地址与认证模式。
- 支持生成诊断报告。
- 支持安装后立即启用与热更新。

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

`AUTO_START=1` 时，开机流程会在 `sys.boot_completed` 后检查可信局域网和共享存储：条件不满足时保持等待，网络出现且共享存储解锁后自动启动。等待由 watcher 的事件循环完成，不使用周期轮询。服务运行期间可信局域网断开时，监听器在 3 秒后复核；确认仍无局域网后停止全部服务并退出。此后重新联网不会自动启动，必须手动启动，或等下一次开机且 `AUTO_START=1`。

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
- 没有兼容 WebUI bridge 时，SMB 服务及命令行控制仍可使用
- Android 10～17 使用原生 Binder 多播锁；Android 9 使用 Java 回退

| Root 管理器 | 安装／服务／CLI | 模块 WebUI | 验证状态 |
|---|---|---|---|
| KernelSU | 支持 | `ksu.exec` | Android 17／OnePlus PLK110 真机验证 |
| KernelSU Next | 预期兼容 | `ksu.exec` | 未真机验证 |
| APatch | 支持 | `ap.exec` | Android 14／OnePlus 8T 验证安装、服务、CLI、原生多播锁和开机等待；WebUI 入口未实际打开验证 |
| Magisk 26.4.2+ | 格式／脚本兼容 | 管理器本身无模块 WebUI；可用 CLI／`action.sh`，或尝试 MMRL／KsuWebUI 等第三方宿主 | 未真机验证 |
| SukiSU／ReSukiSU 等 KernelSU 分支 | 预期兼容 | `ksu.exec` | 未真机验证 |

本模块不依赖 Zygisk 或 metamodule。模块安装脚本使用 Magisk 兼容的 `customize.sh`／`set_perm` 接口；APatch、KernelSU Next 和 KernelSU 分支沿用这套模块格式。通知与多播锁辅助进程使用 root 权限的 `app_process`/系统 Binder，已在 KernelSU 与 APatch 上实测；APatch 管理器已识别模块 WebUI（`web=true`），但 WebUI 页面本身尚未实际打开验证。

当前发布包只包含 ARM64 版 Samba 服务器与 RPC 程序，其他架构会在安装时中止。Samba 编译目标为 API 28（Android 9）；Android 9 使用 Java 多播锁回退。当前真机验证覆盖 Android 14（APatch）与 Android 17（KernelSU）；其他 Android 版本、ROM 与 Root 管理器尚未逐一验证。

## 安装

1. 使用 Magisk、KernelSU、KernelSU Next、APatch 或兼容模块管理器刷入 ZIP。
2. 打开模块页面，进入 WebUI。Magisk 管理器没有原生模块 WebUI 时，可改用命令行或管理器提供的操作按钮；第三方 WebUI 宿主兼容性需单独确认。
3. 按需要设置认证模式、共享路径与共享列表。
4. 点击“启动服务”。

本模块没有 system overlay。安装程序会把新版内容同步到正式模块目录。

## 模块自动更新

本版本在 `module.prop` 中增加了 `updateJson`，指向本仓库的 [`update.json`](https://raw.githubusercontent.com/hgd100000/Android-SMB-Server-Module/main/update.json)。支持 `updateJson` 的模块管理器会读取该清单，并从 GitHub Release 下载新版本。

- 自动更新只对已经安装带 `updateJson` 的版本生效；旧版本需要手动安装一次本版本后，才能启用后续自动更新。
- 更新清单包含 `version`、`versionCode`、`zipUrl` 与 `changelog`；`zipUrl` 指向对应 Release 的安装包，`changelog` 指向该版本的更新日志。
- 发布新版本时，需要同步递增 `module.prop` 的 `version`/`versionCode`、更新仓库根目录 `update.json`，并创建对应 GitHub Release，上传 ZIP 与只包含当前版本的 `changelog.md`（由 `scripts/package_module.py` 从完整 [CHANGELOG.md](https://github.com/hgd100000/Android-SMB-Server-Module/blob/main/CHANGELOG.md) 提取并生成 `dist/changelog.md`）；完整历史保留在仓库根目录 `CHANGELOG.md`。ZIP 文件按 `SMB-Server-V{版本}.zip` 命名（如 `v0.5` → `SMB-Server-V0.5.zip`）。ZIP SHA256 写入 Release 说明，不再上传独立 `.sha256` 附件（历史 `v0.4` 资产保持原样）。
- 测试版使用 `v{目标版本}beta{序号}`（如 `v0.7beta1`、`v0.7beta2`），`versionCode` 沿用上一正式版；正式版使用 `v{目标版本}` 并将 `versionCode` 加 1。日常开发不必急于生成发布包，确认需要测试或发版时再打包。

## 首次设置

默认值：

```ini
AUTO_START=0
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
3. 保持“只绑定指定接口”开启。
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
- 等待期间修改 `AUTO_START=0` 或手动停止：取消等待并退出；
- 断网 3 秒后停止服务并退出监听器；之后重新联网不会自动恢复。

### 协议与接口

| 设置 | 说明 |
|---|---|
| 最低／最高 SMB 协议 | 支持 SMB2_02 至 SMB3_11 |
| Port | 默认 TCP 445 |
| 自动加入当前 IPv4 | 从可信 LAN 接口读取 IPv4／CIDR |
| 只绑定指定接口 | 将 `smbd` 限制在生成的 interfaces 列表 |
| 额外 interfaces／CIDR | 指定当前可信 LAN 的接口名称或手机地址；使用内核回报的实际 CIDR，忽略不存在的地址 |
| WSD 设备名称 | 用于 WSD 发现和设备名称；旧配置键为 `NETBIOS_NAME` |
| Workgroup | SMB Workgroup 名称 |
| Windows 网络发现（WSD） | 启用 wsdd2，使 Windows 10/11 能在“网络”中发现设备 |
| 启用 NetBIOS 名称服务（nmbd） | 默认关闭；启用后启动 nmbd 提供 NetBIOS 名称解析，不启用 SMB1；名称限 15 个字符 |
| 同步系统设备名称（DHCP） | 默认关闭；仅自定义 WSD 名称时同步系统设备名称 |

不接受 `0.0.0.0/0` 作为额外绑定；填入手机地址但掩码不匹配时，会使用当前实际掩码。没有可绑定的可信局域网时，不会只靠短暂出现的 PID 回报启动成功。

`interfaces` 列表始终包含 `127.0.0.1/8`（loopback），用于保留本机 SMB 访问。当前实现中，`BIND_INTERFACES=1` 或 `AUTO_START=1` 时会生成 `bind interfaces only = yes`；两者都为 `0` 时 Samba 改为监听全部接口，此时 loopback 仍会被监听。

WebUI 设置会实时保存。服务运行中修改共享、共享名称或路径时，会触发重启；其他需要重启的设置也会自动应用。通知总开关只影响通知，不会触发 SMB 重启。

## Windows 网络发现（WSD）

内置 `wsdd2`；WebUI 的“协议与接口”中 `WSD_ENABLED` 默认开启，Windows 10/11 可在“网络”中发现本机。

- 使用 `NETBIOS_NAME` 作为设备名、`WORKGROUP` 作为组名；WSD 使用 UDP/TCP 3702，并同时提供 LLMNR（UDP/TCP 5355）。
- 仅绑定当前首个可信局域网接口；Windows 端需开启网络发现并使用专用网络。
- 服务运行且 WSD 开启时会持有 Wi‑Fi 多播锁，停止或关闭后释放；可能略微增加耗电。无法发现时可使用 `\\<手机IP>\InternalStorage`。

## NetBIOS 名称服务（nmbd）

WebUI 的“协议与接口”中提供“启用 NetBIOS 名称服务（nmbd）”开关，配置项为 `NETBIOS_ENABLED`，默认关闭。启用后，模块启动 `nmbd` 并使用当前 `NETBIOS_NAME` 提供 NetBIOS 名称解析；该名称最多 15 个 ASCII 字母、数字或连字符，不能以连字符开头或结尾。

- 仅启用时生成 `disable netbios = no`，并随 SMB 服务启停 `nmbd`；关闭后恢复为 `disable netbios = yes`。
- 保持当前 SMB 最低协议和端口配置，不启用 SMB1。
- WSD 与 `nmbd` 可同时开启；WSD 继续负责 Windows 网络发现。`nmbd` 主要提供传统 NetBIOS 名称解析和旧式 SMB 浏览，macOS Finder 等基于 Bonjour 的发现不在本功能的保证范围内。

## 同步系统设备名称（DHCP）

WebUI 的“协议与接口”中提供“同步系统设备名称（DHCP）”开关，默认关闭。开启后，只有 WSD 设备名称不是默认值 `ANDROIDSMB` 时才会修改系统设备名称。

- 写入 `Settings.Global.revise_device_name`（系统设置里的手机名称）、`global device_name`、`ro.vendor.oplus.market.enname` 和 `net.hostname`；不存在的项只报错，不中止其他写入。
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
MODDIR=/data/adb/modules/smbdwebui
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
| `/data/adb/modules/smbdwebui` | 模块程序及 WebUI |
| `/data/adb/smbdwebui/config.conf` | 非机密用户配置 |
| `/data/adb/smbdwebui/runtime/smb.conf` | 运行时生成的 Samba 配置 |
| `/data/adb/smbdwebui/runtime/log` | 模块与 Samba 日志 |
| `/data/adb/smbdwebui/runtime/private` | Samba passdb 与用户映射 |
| `/data/adb/smbdwebui/runtime/run` | PID 与运行时数据 |
| `/data/adb/smbdwebui/runtime/tmp` | 模块专用临时目录，权限 0700 |

升级时会保留 `config.conf`。解除安装时会先停止服务与监听器，清除模块通知与通知频道（若开启过通知），然后删除整个 `/data/adb/smbdwebui`（包含配置、SMB 密码哈希、Samba passdb、日志与运行时状态）。重新安装会从默认配置开始；如需保留配置，请在卸载前自行备份。通知频道删除优先以 system UID 执行；如果当前 Root 管理器不支持该降权调用，会退化为仅取消当前通知，频道可能仍需在系统通知设置中手动清理。

## 日志与诊断

WebUI 的“查看日志”可以显示模块日志、实时网络诊断与 Samba 日志。

日志只保留本次开机期间的内容；手机重启后会自动清除，不再保留跨重启的历史归档。

`module.log` 超过 1 MiB 时轮转到 `module.log.1`；其他运行日志和诊断文件单文件超过 1 MiB 时自动截断，避免异常输出写满数据分区。媒体扫描的 `am broadcast` 子进程有 30 秒超时，超时只记录一行失败日志并继续处理后续事件。

命令行生成完整诊断报告：

```sh
su
/data/adb/modules/smbdwebui/diagnose.sh
```

诊断内容包括：

- 模块版本
- `smbd` 与 Rust `smbctl` 版本
- 当前设置，但不输出密码
- 当前网络接口与 LAN 判定
- 最近的模块日志与 Samba 日志

汇报问题时请一并提供诊断文件，并先确认其中不包含不希望公开的设备名称、路径、IP 地址或其他环境信息。

### 启动检查与事件恢复

- 启动时确认必要服务器与 RPC 程序可执行，并检查设置端口的 LISTEN socket inode 确实由本模块 `smbd` 持有。
- 启动等待通过 inotify 事件与一次性 5 秒期限驱动；停止时通过 pidfd 发送信号并等待进程退出。
- 启停、设置与认证操作共用 flock；监听器使用非阻塞 `watch.lock` 保证单实例。设置使用同目录临时文件、fsync 与 rename 保存。
- 启动、停止、通知发送和监听器终止都有超时；进程退出后内核会释放 `flock`。控制锁本身是阻塞互斥，当前持锁路径中没有无超时的外部等待；停止/重启时可能短暂排队，但未发现模块内永久自锁。
- 监听器接收 rtnetlink、inotify、CE 属性与 master pidfd 事件；服务运行中遇到配置变更或 `smbd` 崩溃时继续按原有重试策略恢复。
- 监听器只在服务启动时存在，断网确认停止后立即退出；不会因为网络恢复而自动重新拉起 `smbd`。
- 异常记录写入 `module.log`；Samba 标准输出与错误输出保留在 `runtime/log`。
- FUSE 修复启动时通过 `statfs` 检测 `/storage/emulated/0` 的挂载类型；非 FUSE 挂载（例如旧版 Android 的 sdcardfs）只记录一行“跳过”，不执行 FUSE rename/unlink 逻辑。
- 停止服务时会通过 pidfd 发送 SIGTERM，超时后发送 SIGKILL 并等待退出；覆盖 `smbd`、`nmbd`、`samba-dcerpcd`、`rpcd_classic`、`rpcd_lsad`、`rpcd_winreg`、`wsdd2`、原生/Java WSD 多播锁辅助进程和监听器，并清理已退出 Samba worker 遗留的 `runtime/private/msg.sock` 与 `runtime/ncalrpc/np` socket 文件。主界面的“停止 SMB 服务”和维护中心的“停止全部相关服务”执行同一完整流程；一次性通知辅助进程会在停止命令返回前完成或超时回收，不常驻。
- 系统通知默认关闭；开启后启动成功显示“SMB Server／正在运行”，停止后更新为“SMB Server／已停止”。每次发送都启动一次性 `app_process`，直接调用现有通知 Dex，使用独立会话并迁入根 cgroup，最多等待 3 秒，超时则回收，无常驻通知服务。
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
  → 断网 3 秒复核 → 停止服务、写 ENABLED=0、刷新卡片、退出

smbd → samba-dcerpcd → rpcd_classic / rpcd_lsad / rpcd_winreg
```

启动的服务进程与监听器会通过 `setsid` 建立独立会话，并尝试迁入根 cgroup，以脱离 KernelSU、APatch 或 Magisk 管理器的进程组。

## 模块文件

```text
META-INF/                         安装入口
action.sh                        模块管理器动作按钮
control.sh                        Rust 命令行兼容入口
customize.sh                     安装及热更新流程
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
docs/                            验证记录与界面截图
```

`sha256sum.txt` 供人工或发布流程核对文件，目前安装脚本不会强制校验整包哈希。

## 开发构建

Windows 下重新编译 Rust 管理核心：

```powershell
./native/build.ps1 -Ndk <NDK r30 路径>
python scripts/package_module.py
```

`native/build.ps1` 会使用 NDK r30 的 `clang.exe` 链接 `aarch64-linux-android`，Cargo 依赖来自仓库内 `vendor/`，构建时需要 `--offline --locked`。生成的 `smbctl` 会复制到 `bin/smbctl`。

WSD 发现组件 `bin/wsdd2` 的源码在 `native/wsdd2/`，使用相同 NDK 构建：

```powershell
./native/wsdd2/build.ps1 -Ndk <NDK r30 路径>
./native/wsdlock/build-native.ps1 -Ndk <NDK r30 路径>
```

本版使用 Samba 4.25.3 源码重新编译 `smbd`、`nmbd`、四个 RPC 辅助程序和测试用 `smbclient`，模块只打包前六个服务器 ELF；同时更新 Rust 管理核心、WebUI、模块入口脚本和元数据。

通知 Dex 可使用 JDK 17 与 Android SDK 重新构建；Android SDK 只需要 platform 36 和 build-tools 36.0.0，不安装 Android Studio。构建前设置 `JAVA_HOME` 和 `ANDROID_HOME`：

```powershell
./native/notify/build.ps1 -Sdk $env:ANDROID_HOME
./native/wsdlock/build.ps1 -Sdk $env:ANDROID_HOME
```

Samba 4.25.3 构建示例：

```powershell
./build/build.ps1 -DeviceSerial <ARM64 设备序列号>
```

重新打包：

```powershell
python scripts/package_module.py
```

输出到 `dist/SMB-Server-V0.8.zip` 及对应 `.sha256`，同时由脚本生成仅包含当前版本的 `dist/changelog.md`。完整历史保留在仓库根目录 `CHANGELOG.md`。ZIP 中的 `sha256sum.txt` 会由脚本重新生成并校验每个运行时文件。

只重新生成当前版本发布日志、不重建 ZIP：`python scripts/package_module.py --changelog-only`。

Samba 二进制源码构建流程见 [build/build.ps1](build/build.ps1) 及 `build/` 目录内的资料；本版使用 Samba 4.25.3 源码和 NDK r30/API 28 重新生成六个服务器 ELF。构建缓存目录、ADB、MSYS2、GPG 等环境路径按脚本和环境变量自行配置。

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
