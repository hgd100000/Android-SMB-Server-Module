# shellcheck disable=SC2034
SKIPUNZIP=1

MODID=
LIVE_MODPATH=
DATA_DIR="/data/adb/android-smb-server"
CFG="$DATA_DIR/config.conf"
INSTALL_LOG="$DATA_DIR/runtime/log/module.log"
echo "$PATH"
busybox
mkdir -p "$DATA_DIR/runtime/log" 2>/dev/null
log_install() {
  printf '%s pid=%s component=install level=%s stage=%s %s\n'     "$(date '+%Y-%m-%d %H:%M:%S' 2>/dev/null)" "$$" "$1" "$2" "$3"     >> "$INSTALL_LOG" 2>/dev/null
}
replace_module_description() {
  DESC_FILE="$1"
  DESC_LINE="$2"
  DESC_TMP="$1.tmp"
  grep -v '^description=' "$DESC_FILE" > "$DESC_TMP" 2>/dev/null
  printf '%s\n' "$DESC_LINE" >> "$DESC_TMP"
  mv "$DESC_TMP" "$DESC_FILE"
}
log_install INFO INSTALL_START "开始安装/热更新"
ui_print "- 正在安装 SMB Server"
ui_print "- 架构=$ARCH API=$API"
if [ "$ARCH" != "arm64" ]; then
  abort "! 当前构建仅包含 arm64-v8a smbd"
fi

log_install INFO EXTRACT "开始解压模块文件"
ui_print "- 正在解压模块文件"
unzip -o "$ZIPFILE" 'module.prop' -d "$MODPATH" >&2
unzip -o "$ZIPFILE" 'service.sh' 'hotinstall.sh' 'network_watch.sh' 'diagnose.sh' 'action.sh' 'uninstall.sh' 'control.sh' 'LICENSE' 'NOTICE.md' 'sha256sum.txt' -d "$MODPATH" >&2
mkdir -p "$MODPATH/bin" "$MODPATH/webroot"
unzip -o "$ZIPFILE" 'bin/*' 'webroot/*' 'licenses/*' -d "$MODPATH" >&2
touch "$MODPATH/skip_mount"

MODID="$(sed -n 's/^id=//p' "$MODPATH/module.prop" 2>/dev/null | tail -n 1)"
[ -n "$MODID" ] || abort "! module.prop 缺少 id"
LIVE_MODPATH="/data/adb/modules/$MODID"
OLD_MODULE_DESC=
if [ -f "$LIVE_MODPATH/module.prop" ]; then
  OLD_MODULE_DESC="$(grep '^description=' "$LIVE_MODPATH/module.prop" 2>/dev/null | head -n 1)"
fi

cat > "$MODPATH/webroot/runtime-config.js" <<EOF
window.__ANDROID_SMB_MODULE_DIR__ = "/data/adb/modules/$MODID";
window.__ANDROID_SMB_DATA_DIR__ = "$DATA_DIR";
EOF

if [ -n "$OLD_MODULE_DESC" ] && [ -f "$MODPATH/module.prop" ]; then
  replace_module_description "$MODPATH/module.prop" "$OLD_MODULE_DESC"
  log_install INFO MODULE_DESC "保留更新前的模块卡片描述"
fi

chmod 755 "$MODPATH/bin/smbctl"
if SELF_CHECK_OUTPUT="$("$MODPATH/bin/smbctl" selfcheck 2>&1)"; then
  log_install INFO SELF_CHECK "$SELF_CHECK_OUTPUT"
else
  SELF_CHECK_RC=$?
  log_install ERROR SELF_CHECK "exit=$SELF_CHECK_RC $SELF_CHECK_OUTPUT"
  ui_print "! SMB 后端自检失败 (exit=$SELF_CHECK_RC)"
  while IFS= read -r SELF_CHECK_LINE; do
    ui_print "! $SELF_CHECK_LINE"
  done <<EOF
$SELF_CHECK_OUTPUT
EOF
  abort "! 请查看上方具体自检错误"
fi

KSU_HOT=0
if [ "$KSU_HAS_HOT_INSTALL" = "true" ]; then
  KSU_HOT=1
  log_install INFO HOT_INSTALL "KernelSU 原生热安装已请求"
  if [ -x "$LIVE_MODPATH/bin/smbctl" ]; then
    if ! "$MODPATH/bin/smbctl" hot-quiesce; then
      /system/bin/setsid "$LIVE_MODPATH/bin/smbctl" watch </dev/null >>"$INSTALL_LOG" 2>&1 &
      abort "! 无法停止旧 SMB 服务"
    fi
  fi
  export MODULE_HOT_INSTALL_REQUEST=true
  export MODULE_HOT_RUN_SCRIPT=hotinstall.sh
  ui_print "- KernelSU 原生热安装：模块目录切换后激活并验证"
fi

# 记住更新前状态。非 hot-install 流程会用 control.sh stop 写 ENABLED=0；
# 之后只保留 AUTO_START 原值，不再按旧的 ENABLED 自动启动。
WAS_RUNNING=0
OLD_AUTO_START=0
if [ -f "$CFG" ]; then
  OLD_AUTO_START="$(sed -n 's/^AUTO_START=//p' "$CFG" 2>/dev/null | tail -n 1)"
fi
case "$OLD_AUTO_START" in 1) ;; *) OLD_AUTO_START=0 ;; esac

if [ "$KSU_HOT" != "1" ]; then
  log_install INFO WATCHER_STOP "停止更新前的旧 network watcher"
  if [ -x "$LIVE_MODPATH/bin/smbctl" ]; then
    "$LIVE_MODPATH/bin/smbctl" watch-stop || abort "! 无法停止旧的 Rust 监听器"
  fi
  "$MODPATH/bin/smbctl" retire-legacy "$LIVE_MODPATH" || abort "! 无法清理旧监听器"

  if [ -x "$LIVE_MODPATH/control.sh" ]; then
    if sh "$LIVE_MODPATH/control.sh" is_running >/dev/null 2>&1; then WAS_RUNNING=1; fi
    ui_print "- 正在停止当前 smbd 实例以进行热更新"
    sh "$LIVE_MODPATH/control.sh" stop >/dev/null 2>&1 || abort "! 无法停止旧 SMB 服务"
  fi

  "$MODPATH/bin/smbctl" logs-prepare || abort "! 无法准备启动日志"
fi

log_install INFO CONFIG "准备配置目录"
ui_print "- 准备配置目录"
mkdir -p "$DATA_DIR"
if [ ! -f "$CFG" ]; then
  cat > "$CFG" <<'EOF'
AUTO_START=0
ENABLED=0
NOTIFY_ENABLED=0
MIN_PROTOCOL=SMB2_02
MAX_PROTOCOL=SMB3
BIND_INTERFACES=1
INTERFACES_AUTO=1
EXTRA_INTERFACES=
PORT=445
NETBIOS_NAME=ANDROIDSMB
WORKGROUP=WORKGROUP
WSD_ENABLED=1
DEVICE_NAME_SYNC=0
AUTH_MODE=guest
SMB_USERNAME=speedbackup
SHARE_COUNT=1
SHARE_1_NAME=InternalStorage
SHARE_1_PATH=/storage/emulated/0
SHARE_1_READ_ONLY=0
EOF
fi

# 恢复更新前的自启动开关；旧版恢复 ENABLED 的自动启动逻辑已停用：
sed -i "s/^AUTO_START=.*/AUTO_START=$OLD_AUTO_START/" "$CFG" 2>/dev/null

log_install INFO PERMISSION "设置暂存权限"
ui_print "- 正在设置暂存模块权限"
set_perm_recursive "$MODPATH" 0 0 0755 0644
set_perm "$MODPATH/bin/smbd" 0 0 0755
set_perm "$MODPATH/bin/nmbd" 0 0 0755
set_perm "$MODPATH/bin/samba-dcerpcd" 0 0 0755
set_perm "$MODPATH/bin/rpcd_classic" 0 0 0755
set_perm "$MODPATH/bin/rpcd_lsad" 0 0 0755
set_perm "$MODPATH/bin/rpcd_winreg" 0 0 0755
set_perm "$MODPATH/bin/smbctl" 0 0 0755
set_perm "$MODPATH/bin/wsdd2" 0 0 0755
set_perm "$MODPATH/bin/smbwsdlock" 0 0 0755
set_perm "$MODPATH/control.sh" 0 0 0755
set_perm "$MODPATH/action.sh" 0 0 0755
set_perm "$MODPATH/service.sh" 0 0 0755
set_perm "$MODPATH/hotinstall.sh" 0 0 0755
set_perm "$MODPATH/network_watch.sh" 0 0 0755
set_perm "$MODPATH/diagnose.sh" 0 0 0755
set_perm "$MODPATH/uninstall.sh" 0 0 0755

# 此模块没有 system overlay，只是 /data/adb 下的守护进程 + WebUI。
# 将本次安装内容同步到正式模块目录。
if [ "$KSU_HOT" != "1" ] && [ "$MODPATH" != "$LIVE_MODPATH" ]; then
  log_install INFO LIVE_ACTIVATE "同步到正式模块目录"
  ui_print "- 正在立即激活模块"
  mkdir -p "$LIVE_MODPATH"

  # 移除上一版程序与 WebUI，设置保存在独立 DATA_DIR，不会被清除。
  rm -rf "$LIVE_MODPATH/bin" "$LIVE_MODPATH/webroot"
  rm -f "$LIVE_MODPATH/module.prop"         "$LIVE_MODPATH/control.sh"         "$LIVE_MODPATH/action.sh"         "$LIVE_MODPATH/service.sh"         "$LIVE_MODPATH/hotinstall.sh"         "$LIVE_MODPATH/network_watch.sh"         "$LIVE_MODPATH/notify.sh"         "$LIVE_MODPATH/diagnose.sh"         "$LIVE_MODPATH/uninstall.sh"         "$LIVE_MODPATH/README.md"         "$LIVE_MODPATH/sha256sum.txt"         "$LIVE_MODPATH/skip_mount"

  cp -af "$MODPATH/." "$LIVE_MODPATH/" || abort "! 激活实时模块失败"

  set_perm_recursive "$LIVE_MODPATH" 0 0 0755 0644
  set_perm "$LIVE_MODPATH/bin/smbd" 0 0 0755
  set_perm "$LIVE_MODPATH/bin/nmbd" 0 0 0755
set_perm "$LIVE_MODPATH/bin/samba-dcerpcd" 0 0 0755
set_perm "$LIVE_MODPATH/bin/rpcd_classic" 0 0 0755
set_perm "$LIVE_MODPATH/bin/rpcd_lsad" 0 0 0755
set_perm "$LIVE_MODPATH/bin/rpcd_winreg" 0 0 0755
  set_perm "$LIVE_MODPATH/bin/smbctl" 0 0 0755
  set_perm "$LIVE_MODPATH/bin/wsdd2" 0 0 0755
  set_perm "$LIVE_MODPATH/bin/smbwsdlock" 0 0 0755
  set_perm "$LIVE_MODPATH/control.sh" 0 0 0755
  set_perm "$LIVE_MODPATH/action.sh" 0 0 0755
  set_perm "$LIVE_MODPATH/service.sh" 0 0 0755
  set_perm "$LIVE_MODPATH/hotinstall.sh" 0 0 0755
  set_perm "$LIVE_MODPATH/network_watch.sh" 0 0 0755
  [ -f "$LIVE_MODPATH/bin/smbnotify.dex" ] && set_perm "$LIVE_MODPATH/bin/smbnotify.dex" 0 0 0644
  set_perm "$LIVE_MODPATH/diagnose.sh" 0 0 0755
  set_perm "$LIVE_MODPATH/uninstall.sh" 0 0 0755
fi

# 只使用正式模块目录刷新状态。更新前服务确实在运行时，才用新版重启；
# 启动流程会按可信任局域网与 AUTO_START 规则执行，并由原生 start 拉起监听器。
# KSU native hot install activates from hotinstall.sh after the directory swap.
if [ "$KSU_HOT" != "1" ]; then
ACTIVE_CONTROL="$LIVE_MODPATH/control.sh"
if [ "$MODPATH" = "$LIVE_MODPATH" ]; then
  ACTIVE_CONTROL="$MODPATH/control.sh"
fi

if [ -x "$ACTIVE_CONTROL" ]; then
  if [ "$WAS_RUNNING" = "1" ]; then
    ui_print "- 更新前 SMB 服务运行中，正在用新版重启"
    sh "$ACTIVE_CONTROL" start >/dev/null 2>&1 || ui_print "! 重启失败，请查看 WebUI 日志"
  else
    sh "$ACTIVE_CONTROL" refresh_card >/dev/null 2>&1
  fi
fi

# 管理器的暂存目录可能在安装结束时覆盖正式模块目录；把最终卡片描述同步回去。
if [ "$MODPATH" != "$LIVE_MODPATH" ] && [ -f "$LIVE_MODPATH/module.prop" ] && [ -f "$MODPATH/module.prop" ]; then
  FINAL_MODULE_DESC="$(grep '^description=' "$LIVE_MODPATH/module.prop" 2>/dev/null | head -n 1)"
  if [ -n "$FINAL_MODULE_DESC" ]; then
    replace_module_description "$MODPATH/module.prop" "$FINAL_MODULE_DESC"
    set_perm "$MODPATH/module.prop" 0 0 0644
  fi
fi

ACTIVE_MODDIR="$LIVE_MODPATH"
[ "$MODPATH" = "$LIVE_MODPATH" ] && ACTIVE_MODDIR="$MODPATH"

# 直接覆盖已有模块安装时，移除已退役的辅助程序。
rm -f "$MODPATH/bin/propwait" "$ACTIVE_MODDIR/bin/propwait"
if "$ACTIVE_MODDIR/bin/smbctl" propwait equals sys.boot_completed "$(getprop sys.boot_completed)" 1000 >/dev/null 2>&1; then
  log_install INFO PROPWAIT_SELFTEST "Rust 属性等待自检通过"
else
  abort "Rust 属性等待自检失败"
fi

rm -rf "$ACTIVE_MODDIR/logs" 2>/dev/null
ln -s "$DATA_DIR/runtime/log" "$ACTIVE_MODDIR/logs" 2>/dev/null
log_install INFO LOG_LINK "建立日志链接 logs -> $DATA_DIR/runtime/log"

rm -f "$DATA_DIR/runtime/cache/smbd_version"
log_install INFO INSTALL_DONE "安装/热更新完成"
ui_print "- 完成"
ui_print "- 如管理器暂时无法打开 WebUI，可能需要重启一次后再试"
ui_print "- WebUI 需要 Android System WebView 96+；如无法打开页面，请更新 Android System WebView"
fi
