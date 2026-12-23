# 构建环境与步骤

本项目在 Windows 上使用 PowerShell 脚本构建。推荐 PowerShell 7；Windows PowerShell 5.1 也应可用。以下命令均从仓库根目录执行。

## 需要准备的工具

| 用途 | 要求 |
|---|---|
| 基础工具 | Git for Windows、PowerShell、Python 3 |
| Samba 构建 | MSYS2（默认安装到 `C:\msys64`），并确保 `bash`、`python3`、`perl`、`make`、`libtool`、`pkg-config` 可用 |
| Android 交叉编译 | Android NDK **r30**（脚本会检查版本） |
| Samba 构建验证 | 可用的 ADB、一台已连接的 ARM64 Android 设备 |
| Rust 管理核心 | Rust/Cargo，以及 `aarch64-linux-android` 目标 |
| WebUI | Node.js 22.12+ 和 npm |
| Java Dex | JDK 17、Android SDK platform 36、build-tools 36.0.0 |

`build/build.ps1` 会在需要时通过 `pacman` 安装 UCRT64 GCC 和 Flex/Bison；首次运行需要网络。MSYS2 的 `bash`、`python3`、`perl`、`make`、`libtool`、`pkg-config` 仍需先准备好。

安装 Rust 目标（已经安装过可跳过）：

```powershell
rustup target add aarch64-linux-android
```

## 环境变量

脚本默认使用常见安装位置，也支持以下环境变量覆盖：

| 变量 | 用途 |
|---|---|
| `DSH_ANDROID_NDK` | NDK r30 路径；也支持 `ANDROID_NDK_ROOT`、`ANDROID_NDK_HOME` |
| `DSH_MSYS_ROOT` | MSYS2 根目录；也支持 `MSYS2_ROOT`，默认 `C:\msys64` |
| `DSH_MSYS_BASH` | MSYS2 的 `bash.exe` 路径 |
| `DSH_ADB` | `adb.exe` 路径；未设置时会尝试 `ANDROID_SDK_ROOT`、`ANDROID_HOME` 下的 `platform-tools` |
| `DSH_GPG` | GPG 可执行文件；未设置时使用 PATH 中的 `gpg.exe`，否则使用 Git for Windows 的默认位置 |
| `DSH_SAMBA_BUILD_CACHE` | Samba 构建缓存；也支持 `SAMBA_BUILD_CACHE`，默认 `%USERPROFILE%\SambaAndroidBuild` |
| `ANDROID_HOME` | Java Dex 构建脚本的 SDK 路径；也可以用 `-Sdk` 显式传入 |
| `JAVA_HOME` | JDK 17；`javac` 需要位于 PATH 中 |

`build/upstream-source/` 已保存构建所需的上游源码、签名和公钥。Samba 构建脚本会优先使用这些文件作为种子；缺少的源码或签名才会联网下载。NDK、MSYS2、Android SDK、JDK 和 Node.js 仍需自行安装。

## 构建命令

### Rust 管理核心

```powershell
./native/build.ps1 -Ndk <NDK r30 路径>
```

脚本使用仓库内 `native/smbctl/vendor/` 离线构建，并把结果复制到 `bin/smbctl`。

### WebUI

```powershell
Set-Location webui
npm ci
npm run check
npm run build
Set-Location ..
```

构建目标固定为 WebView 96（Chrome 96），不生成旧 WebView 兼容包。`webroot/index.html` 带有旧 WebView 更新提示。

### WSD 原生组件

```powershell
./native/wsdd2/build.ps1 -Ndk <NDK r30 路径>
./native/wsdlock/build-native.ps1 -Ndk <NDK r30 路径>
```

### Java Dex 组件

需要先设置 `JAVA_HOME`，并让 `javac` 位于 PATH：

```powershell
./native/notify/build.ps1 -Sdk $env:ANDROID_HOME
./native/wsdlock/build.ps1 -Sdk $env:ANDROID_HOME
```

### Samba

Samba 交叉配置需要一台已通过 ADB 连接的 ARM64 设备；只用于构建期检查，不会安装模块：

```powershell
./build/build.ps1 -SambaVersion 4.25.4 -BuildProfile size -BuildScope all -DeviceSerial <设备序列号>
```

如果当前只连接了一台设备，可以省略 `-DeviceSerial`。`-BuildProfile size` 是当前发布配置；`-BuildScope all` 会构建服务器 ELF 和测试用 `smbclient`，`-BuildScope server` 只构建服务器 ELF。如需清理 Samba 工作缓存后重建，可以加 `-Clean`。

模块只打包 `smbd`、`nmbd`、`samba-dcerpcd`、`rpcd_classic`、`rpcd_lsad` 和 `rpcd_winreg`；测试用 `smbclient` 不进入发布包。

#### Samba 重建注意事项

- 六个服务器 ELF 需要复制到 `bin/`；`smbclient` 不进入模块包
- 可用 NDK 中的 `llvm-readelf.exe` 检查 ELF 是否残留 `PT_INTERP` / `DT_NEEDED`
- MSYS2 基础包通过 `pacman` 准备；若 pacman 因 TLS 失败，可在 `pacman.conf` 使用 `curl` 作为 `XferCommand`，编辑后确认文件无 BOM
- GPG 有可能在成功时也写 stderr；PowerShell 5.1 下应检查退出码，不要把所有 stderr 当成失败
- 修改 `--nonshared-binary` 等 Samba 构建参数后，需要清理旧的 Waf 配置缓存（例如旧缓存中的 `.android-samba-server-configured` 标记），否则可能沿用旧目标
- `nmbd` 的 Waf 目标名是 `nmbd`，输出路径为 `source3\nmbd\nmbd`
- `nmbd` 必须静态链接；`patch-samba.py` 白名单和 `nmbd: socket dir = $RUNTIME/nmbd` 配置需要保留
- 加密依赖（GMP、Nettle、Libtasn1、GnuTLS）的目录和版本由 `build-crypto.sh` 的版本标记管理；改动版本后会自动清理并重建 `android-prefix-r30-api28`，不要复用旧静态库。GnuTLS 3.8.14 起需要外部 Libtasn1，`patch-samba.py` 会在 Samba 的 GnuTLS 系统库检查中补上 `tasn1` 链接项

### 打包

```powershell
python scripts/package_module.py
```

脚本生成 `dist/SMB-Server-V{版本}.zip`、对应的 `.sha256` 和仅包含当前版本的 `dist/changelog.md`。发布前请同步检查 `module.prop`、`update.json` 和 `SOURCE_SHA256SUMS.txt`。

只重新生成当前版本发布日志、不重建 ZIP：

```powershell
python scripts/package_module.py --changelog-only
```

### 源码清单

`SOURCE_SHA256SUMS.txt` 记录 Git 已跟踪文件的 SHA256，用于核对源码完整性；生成时排除该清单自身。最终源码修改完成并暂存后重新生成并提交。不要通过删除文件来让检查通过。
