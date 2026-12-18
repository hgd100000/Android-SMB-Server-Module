#!/system/bin/sh
MODDIR=${0%/*}
"$MODDIR/bin/smbctl" watch-stop
"$MODDIR/bin/smbctl" stop
if [ -f "$MODDIR/bin/smbnotify.dex" ]; then
  # The notification channel belongs to the android/system package; run the
  # cancel helper as UID 1000 so it can also delete that channel.
  cleaned=0
  if command -v su >/dev/null 2>&1 && su 1000 -c \
    "CLASSPATH=$MODDIR/bin/smbnotify.dex /system/bin/app_process /system/bin com.smbserver.android.SmbNotifyUtil cancel" \
    >/dev/null 2>&1; then
    cleaned=1
  fi
  if [ "$cleaned" -ne 1 ]; then
    CLASSPATH="$MODDIR/bin/smbnotify.dex" /system/bin/app_process /system/bin \
      com.smbserver.android.SmbNotifyUtil cancel >/dev/null 2>&1
  fi
fi
# Remove all module-owned data on uninstall: config, credentials, logs and Samba runtime.
rm -rf /data/adb/android-smb-server
