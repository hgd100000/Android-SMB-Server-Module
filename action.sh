#!/system/bin/sh
MODDIR=${0%/*}
CTL="$MODDIR/bin/smbctl"
if "$CTL" is_running >/dev/null 2>&1; then
  echo "- 停止 SMB 服务器"
  "$CTL" stop
else
  echo "- 启动 SMB 服务器"
  "$CTL" start
fi
"$CTL" refresh_card >/dev/null 2>&1
"$CTL" status_text
