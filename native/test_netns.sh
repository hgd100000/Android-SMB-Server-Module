#!/system/bin/sh
# Test driver only. Run under `su -c 'unshare -n sh ...'` on the spare device.
set -eu
export ANDROID_SMB_DATA=/data/local/tmp/smb-rust-test/data
CTL=/data/local/tmp/smb-rust-test/module/bin/smbctl
cleanup() { "$CTL" watch-stop; "$CTL" stop; }
trap cleanup EXIT
wait_state() {
  attempts=0
  while [ "$attempts" -lt 100 ]; do
    if "$CTL" status | grep -q "$1"; then return 0; fi
    attempts=$((attempts + 1))
    sleep .2
  done
  echo "FAIL waiting for $1" >&2
  exit 1
}
wait_no_process() {
  pid="$1"
  attempts=0
  while [ "$attempts" -lt 100 ]; do
    [ -e "/proc/$pid" ] || return 0
    attempts=$((attempts + 1))
    sleep .2
  done
  echo "FAIL process $pid still present" >&2
  exit 1
}
ip link set lo up
ip link add ethsmbrust type dummy
ip addr add 10.223.1.1/24 dev ethsmbrust
ip link set ethsmbrust up
"$CTL" set_config AUTH_MODE=guest SHARE_COUNT=1 SHARE_1_NAME=RustNetns
"$CTL" start
wait_state '"running":true'
attempts=0
while [ ! -s "$ANDROID_SMB_DATA/runtime/watch.pid" ]; do
  attempts=$((attempts + 1))
  [ "$attempts" -lt 100 ] || { echo 'FAIL watcher pid missing' >&2; exit 1; }
  sleep .2
done
echo 'PASS trusted LAN starts service with native watcher'
before=$(cat "$ANDROID_SMB_DATA/runtime/run/smbd.pid")
ip addr replace 10.223.1.1/24 dev ethsmbrust
sleep 1
after=$(cat "$ANDROID_SMB_DATA/runtime/run/smbd.pid")
[ "$before" = "$after" ]
echo 'PASS duplicate address event keeps existing service'
wpid=$(cat "$ANDROID_SMB_DATA/runtime/watch.pid")
ip addr del 10.223.1.1/24 dev ethsmbrust
wait_state '"running":false'
wait_state '"processRunning":false'
wait_no_process "$wpid"
echo 'PASS LAN loss stops service and watcher exits'
if "$CTL" start >/dev/null 2>&1; then
  echo 'FAIL start succeeded without trusted LAN' >&2
  exit 1
fi
wait_state '"running":false'
[ ! -e "$ANDROID_SMB_DATA/runtime/watch.pid" ]
echo 'PASS no trusted LAN: start refused and no watcher'
ip addr add 10.223.1.2/24 dev ethsmbrust
sleep 4
wait_state '"running":false'
[ ! -e "$ANDROID_SMB_DATA/runtime/watch.pid" ]
echo 'PASS LAN reconnect does not auto-start'
"$CTL" start
wait_state '"running":true'
echo 'PASS manual start after reconnect succeeds'
