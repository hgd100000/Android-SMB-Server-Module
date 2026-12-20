# wsdd2 源码说明

- 项目：wsdd2（WSD/LLMNR Discovery/Name Service Daemon）
- 公开镜像：https://github.com/Asuswrt-Merlin/wsdd2
- 固定提交：`6a920894a42dd031e26c4516a65d73766b14d50b`
- 许可证：GPL-3.0-only，见本目录 `LICENSE` 及 `licenses/third-party/wsdd2/LICENSE`。
- 编译文件：`wsdd2.c`、`wsd.c`、`llmnr.c`，使用 Android NDK r30、API 28 的 ARM64 clang。
- 构建命令：`./native/wsdd2/build.ps1 -Ndk <NDK r30 路径>`。
- 本目录包含完整上游 C 源码、头文件、构建文件和文档；本地修改了 `init_sysinfo` 的默认名称处理和空别名默认值，避免在无 `testparm` 的 Android 环境中查询主机参数。
