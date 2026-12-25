#!/system/bin/sh
MODDIR=${0%/*}
MODID="$(sed -n 's/^id=//p' "$MODDIR/module.prop" 2>/dev/null | tail -n 1)"
[ -n "$MODID" ] || exit 2
[ "$MODDIR" = "/data/adb/modules/$MODID" ] || exit 2
RUNTIME=/data/adb/android-smb-server/runtime
CFG=/data/adb/android-smb-server/config.conf

# KSU may report a successful directory swap even if this callback fails.
# Keep its reboot indicator until the new service state has been verified.
touch "$MODDIR/update" || exit 1
mkdir -p "$RUNTIME/log" || exit 1
printf 'activating\n' > "$RUNTIME/hotinstall.state" || exit 1

hot_fail() {
  printf 'failed: %s\n' "$1" > "$RUNTIME/hotinstall.state"
  echo "! SMB hot activation failed: $1; reboot required"
  exit 1
}

"$MODDIR/bin/smbctl" hot-activate || hot_fail 'initial reconciliation'
rm -rf "$MODDIR/logs"
ln -s "$RUNTIME/log" "$MODDIR/logs" || hot_fail 'log link'

ENABLED="$(sed -n 's/^ENABLED=//p' "$CFG" 2>/dev/null | tail -n 1)"
case "$ENABLED" in 1) ;; *) ENABLED=0 ;; esac

if [ "$ENABLED" = "1" ]; then
  /system/bin/setsid "$MODDIR/bin/smbctl" watch </dev/null >>"$RUNTIME/log/module.log" 2>&1 &
  _i=0
  while [ "$_i" -lt 100 ]; do
    _pid=$(cat "$RUNTIME/watch.pid" 2>/dev/null)
    case "$_pid" in ''|*[!0-9]*) ;; *)
      if [ "$(readlink "/proc/$_pid/exe")" = "$MODDIR/bin/smbctl" ] && kill -0 "$_pid" 2>/dev/null; then
        "$MODDIR/bin/smbctl" refresh_card || hot_fail 'status publication'
        printf 'ready\n' > "$RUNTIME/hotinstall.state" || hot_fail 'state publication'
        rm -f "$MODDIR/update" || hot_fail 'update marker'
        echo '- SMB hot activation verified; no reboot required'
        exit 0
      fi ;;
    esac
    sleep 0.05
    _i=$((_i+1))
  done
  hot_fail 'Rust watcher readiness timeout'
fi

# A deliberately stopped service stays stopped; there is no watcher to verify.
"$MODDIR/bin/smbctl" watch-stop >/dev/null 2>&1 || true
"$MODDIR/bin/smbctl" refresh_card || hot_fail 'status publication'
printf 'ready\n' > "$RUNTIME/hotinstall.state" || hot_fail 'state publication'
rm -f "$MODDIR/update" || hot_fail 'update marker'
echo '- SMB hot activation verified; service was stopped'
