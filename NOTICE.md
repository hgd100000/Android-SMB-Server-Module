# 来源、许可证与第三方组件通知

本文件记录上游来源、本项目许可证关系和第三方组件信息。完整许可文本位于根目录 `LICENSE`、`licenses/`、`build/upstream-source/` 和 `native/smbctl/vendor/`。

## 1. 上游来源与署名

本项目衍生自 [YAWAsau/Android-_SMB_For_KSU](https://github.com/YAWAsau/Android-_SMB_For_KSU)。

- 原项目：`YAWAsau/Android-_SMB_For_KSU`
- 原项目作者：YAWAsau 及贡献者
- 原项目许可证：GNU GPL v3（上游 `LICENSE`）；上游 Rust `smbctl` 保留 `GPL-3.0-or-later` 声明
- 本项目许可证：GNU GPL v3（根目录 `LICENSE`）
- 上游代码基线：`086ab96de685faa2623ddeedc13512cd2751aed0`（v0.3.17 之后的 README 更新）
- 当前独立维护：Neet（hgd100000）及贡献者
- 主要修改：WebUI、管理核心、网络接口、配置备份、诊断和发布流程等，详见源码仓库的 [CHANGELOG.md](https://github.com/hgd100000/Android-SMB-Server-Module/blob/main/CHANGELOG.md)

原项目的提交历史、作者信息、版权和许可声明均保留在本仓库的 Git 历史及许可证文件中。上游 `v0.3.18` 尚未合并。

本项目与上游项目独立维护，不代表上游作者或贡献者的官方发布，也不表示上游对本项目的修改作出背书。GitHub 上的 fork network 状态不影响本项目的 GPLv3 义务；即使用户界面不再显示 fork 关系，本项目仍然是上游项目的 GPLv3 衍生作品。

通知发送组件 `native/notify` 改编自 [YAWAsau/Mount_plus](https://github.com/YAWAsau/Mount_plus) 的 `dex_notify/app/src/main/java/com/xayah/dex/NotificationUtil.java`。该改编组件已存在于上游 SMB 仓库中并随上游以 GPLv3 发布；Mount_plus 仓库自身当前没有独立的许可证文件。若后续直接从 Mount_plus 获取新版本代码，建议先确认授权。来源说明见 [native/notify/README.md](native/notify/README.md)。

## 2. 本项目许可证

- 仓库根目录 [LICENSE](LICENSE) 为 **GPLv3** 全文；本项目基于该 GPLv3 上游项目。
- 除第三方组件和文件内另有许可声明外，项目代码按 GPLv3 提供；上游 `native/smbctl/Cargo.toml` 保留原有的 `GPL-3.0-or-later` 声明。
- 第三方组件的许可证不会因本项目采用 GPLv3 而改变，仍以各组件自己的许可证为准。

## 3. Samba

- 版本：**Samba 4.25.4**
- 许可证：**GPL-3.0-or-later**；部分组件为 **LGPL-3.0-or-later**，具体以各文件为准。
- 源码归档：`build/upstream-source/samba-4.25.4.tar.gz`，签名和公钥在同目录。
- 构建资料：`build/tools/samba_android/`，包括 `build-samba.sh`、`patch-samba.py`、`build-crypto.sh` 等。
- Samba 源码包内附带的第三方组件许可证（包括 Heimdal、popt、quic、ldb、talloc、tdb、tevent 等）已提取到 `licenses/third-party/samba/`；完整许可证文本也保留在源码归档中。

## 4. Samba 构建依赖

| 组件 | 版本 | 许可证 | 源码归档 |
|---|---|---|---|
| GMP | 6.3.0 | LGPL-3.0-or-later 或 GPL-2.0-or-later | `build/upstream-source/gmp-6.3.0.tar.xz` |
| Nettle | 4.0 | LGPL-3.0-or-later 或 GPL-2.0-or-later | `build/upstream-source/nettle-4.0.tar.gz` |
| Libtasn1 | 4.21.0 | LGPL-2.1-or-later | `build/upstream-source/libtasn1-4.21.0.tar.gz` |
| GnuTLS | 3.8.14 | LGPL-2.1-or-later | `build/upstream-source/gnutls-3.8.14.tar.xz` |
| Parse::Yapp | 1.21 | GNU GPL 或 Artistic License | `build/upstream-source/Parse-Yapp-1.21.tar.gz` |

- GMP、Nettle、GnuTLS、Libtasn1 的顶层许可证文件已提取到 `licenses/third-party/`。GnuTLS 源码同时包含其内部组件（如 minitasn1、libunistring）以及对应许可文件，详见源码归档和 `licenses/third-party/gnutls/`。
- Parse::Yapp 是构建时工具；其 COPYRIGHT 说明已提取到 `licenses/third-party/parse-yapp/COPYRIGHT.txt`。

## 5. Rust 依赖

`native/smbctl` 的直接依赖及通过 Cargo 使用的附加 crate：

| Crate | 版本 | 许可证 |
|---|---|---|
| libc | 0.2.192 | MIT OR Apache-2.0 |
| md4 | 0.11.0 | MIT OR Apache-2.0 |
| serde_json | 1.0.157 | MIT OR Apache-2.0 |
| block-buffer | 0.12.3 | MIT OR Apache-2.0 |
| const-oid | 0.10.3 | MIT OR Apache-2.0 |
| crypto-common | 0.2.2 | MIT OR Apache-2.0 |
| digest | 0.11.3 | MIT OR Apache-2.0 |
| hybrid-array | 0.4.16 | MIT OR Apache-2.0 |
| itoa | 1.0.18 | MIT OR Apache-2.0 |
| memchr | 2.8.3 | Unlicense OR MIT |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 |
| quote | 1.0.47 | MIT OR Apache-2.0 |
| serde | 1.0.229 | MIT OR Apache-2.0 |
| serde_core | 1.0.229 | MIT OR Apache-2.0 |
| serde_derive | 1.0.229 | MIT OR Apache-2.0 |
| syn | 3.0.3 | MIT OR Apache-2.0 |
| typenum | 1.20.1 | MIT OR Apache-2.0 |
| unicode-ident | 1.0.24 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| zmij | 1.0.23 | MIT |

Rust 依赖的许可证文件在源码中保留于 `native/smbctl/vendor/<crate>/`；模块 ZIP 中的副本集中放在 `licenses/third-party/rust/<crate>/`。

## 6. WSD 发现组件

- **wsdd2**：WSD/LLMNR Discovery/Name Service Daemon。
- 源码镜像：https://github.com/Asuswrt-Merlin/wsdd2 （固定提交 `6a920894a42dd031e26c4516a65d73766b14d50b`）。
- 许可证：**GPL-3.0-only**；源码和许可证位于 `native/wsdd2/`。
- 构建脚本：`native/wsdd2/build.ps1`，使用 Android NDK r30 API 28 生成 ARM64 动态可执行文件 `bin/wsdd2`。
- wsdd2 用于 Windows 10/11 的 WSD 网络发现，并同时提供 LLMNR 名称解析。

## 7. WebUI 前端依赖

WebUI 使用 Svelte 5，源码位于 `webui/`，构建产物写入 `webroot/`。

| 组件 | 版本 | 许可证 | 分发方式 |
|---|---|---|---|
| Svelte | 5.62.0 | MIT | 客户端运行时随 `webroot/assets/*.js` 打包 |
| clsx | 2.1.1 | MIT | 由 Svelte 运行时引入并打包 |
| esm-env | 1.2.2 | MIT | 由 Svelte 运行时引入并打包 |

- 许可证原文：`licenses/third-party/svelte/LICENSE.md`、`licenses/third-party/clsx/LICENSE`、`licenses/third-party/esm-env/LICENSE.md`。
- 构建工具（Vite 8.4.4、`@sveltejs/vite-plugin-svelte` 7.3.3、TypeScript 5.9.3、`svelte-check`）只用于开发和构建，不随模块 WebUI 分发。
- WebUI 不使用 Material Web、Miuix、远程字体、远程 CSS 或 CDN。

## 8. 源码与发布说明

- 源码仓库：https://github.com/hgd100000/Android-SMB-Server-Module
- 当前模块 ZIP 随包提供本通知、`LICENSE` 和 `licenses/` 下的许可证文本；对应源码、上游源码归档（`build/upstream-source/`）及构建脚本保存在源码仓库。
- 分发修改后的程序或二进制文件时，需继续提供相应源代码、许可证文本和构建说明。
- 本文件用于记录来源和许可证，不构成法律意见。
