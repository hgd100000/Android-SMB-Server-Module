#!/system/bin/sh
MODDIR=${0%/*}
# 开机由原生 boot 根据 AUTO_START 与可信任局域网状态决定复位或正常启动。
# 原版常驻监听入口已由原生启动流程按需拉起：
# exec "$MODDIR/bin/smbctl" watch
exec "$MODDIR/bin/smbctl" boot
