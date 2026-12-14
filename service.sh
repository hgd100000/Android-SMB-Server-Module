#!/system/bin/sh
MODDIR=${0%/*}
# 开机由原生 boot 等待可信局域网与存储解锁；满足条件后按需拉起服务。
exec "$MODDIR/bin/smbctl" boot
