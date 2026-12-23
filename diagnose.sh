#!/system/bin/sh
MODDIR=${0%/*}
LOGDIR=/data/adb/android-smb-server/runtime/log
mkdir -p "$LOGDIR"

OUT="$LOGDIR/diagnose_$(date '+%Y%m%d-%H%M%S').log"
{
  "$MODDIR/bin/smbctl" --version
  "$MODDIR/bin/smbctl" diagnose
  "$MODDIR/bin/smbctl" log
} > "$OUT" 2>&1

# Keep only the latest five reports from the current boot, including this one.
set -- "$LOGDIR"/diagnose_*.log
while [ "$#" -gt 5 ]; do
  [ -f "$1" ] && rm -f "$1"
  shift
done

cat "$OUT"
echo "诊断报告: $OUT"
