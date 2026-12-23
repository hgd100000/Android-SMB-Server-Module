# 第三方组件与许可证通知

本文件记录本项目使用的第三方组件、许可证标识和源码位置，是对 [README.md](README.md) 的补充。完整许可文本位于根目录 `LICENSE`、`licenses/`、`build/upstream-source/` 和 `native/smbctl/vendor/`。

## 1. 上游项目与通知组件

- **上游项目**：[YAWAsau/Android-_SMB_For_KSU](https://github.com/YAWAsau/Android-_SMB_For_KSU)，许可证 **GPL-3.0**；上游的 `LICENSE`、Git 历史和版本 Tag 均保留。
- 本项目是基于该上游项目的衍生作品；上游原始署名、许可证和 Git 提交历史继续保留。详见 [NOTICE.md](NOTICE.md)。
- **通知发送组件**：`native/notify` 改编自 [YAWAsau/Mount_plus](https://github.com/YAWAsau/Mount_plus) 的 `dex_notify/app/src/main/java/com/xayah/dex/NotificationUtil.java`。该改编组件已存在于上游 SMB 仓库中并随上游以 GPLv3 发布；Mount_plus 仓库自身当前没有独立的许可证文件。若后续直接从 Mount_plus 获取新版本代码，建议先确认授权。来源说明见 [native/notify/README.md](native/notify/README.md)。

## 2. 本项目许可证说明

- 仓库根目录 [LICENSE](LICENSE) 为 **GPLv3** 全文；本项目基于该 GPLv3 上游项目。
- 除第三方组件和文件内另有许可声明外，项目代码按 GPLv3 提供；上游 `native/smbctl/Cargo.toml` 保留原有的 `GPL-3.0-or-later` 声明。
- 本次调整不将整个仓库声明为 GPL-3.0-or-later；第三方组件的许可证不会因本项目采用 GPLv3 而改变，仍以各组件自己的许可证为准。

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

- GMP、Nettle、GnuTLS 的顶层许可证文件已提取到 `licenses/third-party/`。GnuTLS 源码同时包含其内部组件（如 minitasn1、libunistring）以及对应许可文件，详见源码归档和 `licenses/third-party/gnutls/`。
- Parse::Yapp 是构建时工具；其 COPYRIGHT 说明已提取到 `licenses/third-party/parse-yapp/COPYRIGHT.txt`。

## 5. Rust 依赖

`native/smbctl` 的直接依赖及通过 Cargo 使用的附加 crate：

| Crate | 版本 | 许可证 |
|---|---|---|
| libc | 0.2.191 | MIT OR Apache-2.0 |
| md4 | 0.10.2 | MIT OR Apache-2.0 |
| serde_json | 1.0.157 | MIT OR Apache-2.0 |
| block-buffer | 0.10.4 | MIT OR Apache-2.0 |
| crypto-common | 0.1.7 | MIT OR Apache-2.0 |
| digest | 0.10.7 | MIT OR Apache-2.0 |
| generic-array | 0.14.7 | MIT |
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
| version_check | 0.9.5 | MIT/Apache-2.0 |
| zmij | 1.0.23 | MIT |

Rust 依赖的许可证文件保留在 `native/smbctl/vendor/<crate>/` 中；从下一次模块打包开始，这些文件会随模块 ZIP 一并提供。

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
- 上游第三方源码归档保存在 `build/upstream-source/`。
- 现有 `v0.4` 模块 Release 的 ZIP 早于本通知；下一次模块发布（计划为 `v0.5`）会随 ZIP 提供本通知、`licenses/` 许可证文本和 Rust 依赖许可证。
- 本文件用于记录来源和许可证，不构成法律意见。
