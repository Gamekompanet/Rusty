#!/usr/bin/env bash
# Actual Rusty GTK settings flow on a disposable profile.
set -euo pipefail
app=$(realpath "$1")
out=$(realpath -m "$2")
root=$(realpath "$(dirname "$0")")
mkdir -p "$out"
profile=$(mktemp -d)
export XDG_DATA_HOME="$profile/data" XDG_CONFIG_HOME="$profile/config" XDG_CACHE_HOME="$profile/cache" GDK_BACKEND=x11 NO_AT_BRIDGE=0
mkdir -p "$XDG_DATA_HOME" "$XDG_CONFIG_HOME" "$XDG_CACHE_HOME"
fixture="$profile/test-wallpaper.png"
convert -size 960x540 gradient:'#136b8c-#17223c' "$fixture"
openbox --sm-disable > "$out/window-manager.log" 2>&1 & wm=$!
# Openbox may take longer on a loaded hosted runner. Wait for the EWMH handshake.
for _ in $(seq 1 35); do
  if xprop -root _NET_SUPPORTING_WM_CHECK 2>/dev/null | grep -q 'window id # 0x'; then break; fi
  sleep .2
done
sleep .5
pid=""
stop(){
 if [[ -n "${wid:-}" ]];then
   # Graceful GTK/WM close first; AppImage extract-and-run may have a separate child PID.
   actual=$(xdotool getwindowpid "$wid" 2>/dev/null||true)
   xdotool windowclose "$wid" 2>/dev/null||true
   for _ in $(seq 1 30);do xdotool getwindowname "$wid" >/dev/null 2>&1 || break;sleep .1;done
   if xdotool getwindowname "$wid" >/dev/null 2>&1 && [[ -n "$actual" ]];then kill "$actual" 2>/dev/null||true;fi
   for _ in $(seq 1 30);do xdotool getwindowname "$wid" >/dev/null 2>&1 || break;sleep .1;done
 fi
 if [[ -n "$pid" ]];then kill "$pid" 2>/dev/null||true;wait "$pid" 2>/dev/null||true;pid="";fi
 wid=""
}
cleanup(){ code=$?; if [[ $code != 0 ]];then import -window root "$out/failure-desktop.png" 2>/dev/null || true;fi;stop;kill "$wm" 2>/dev/null||true;rm -rf "$profile"; }
trap cleanup EXIT
start(){
 "$app" --appimage-extract-and-run >> "$out/browser.log" 2>&1 & pid=$!
 wid=""
 for _ in $(seq 1 50);do wid=$(xdotool search --onlyvisible --name 'rusty$' 2>/dev/null|tail -1||true);[[ -n "$wid" ]]&&break;sleep .25;done
 [[ -n "$wid" ]]||{ cat "$out/browser.log";exit 1; }
 xdotool windowraise "$wid"
 for _ in $(seq 1 15);do if xdotool windowactivate --sync "$wid";then break;fi;sleep .3;done
 xdotool windowfocus --sync "$wid"
 xdotool windowmove --sync "$wid" 0 0
 xdotool windowsize --sync "$wid" 1180 760
 sleep 1
}
click_accessible(){
 read -r x y < <(/usr/bin/python3 "$root/find-accessible.py" "$1")
 xdotool mousemove "$x" "$y" click 1
 sleep .4
}
open_theme(){
 xdotool mousemove --window "$wid" 1108 26 click 1
 sleep 1.4
 import -window "$wid" "$out/settings.png"
 grep -q 'rusty appearance: settings entry added' "$out/browser.log"
 click_accessible 'Тема оформления'
 dialog=""
 for _ in $(seq 1 30);do dialog=$(xdotool search --onlyvisible --name 'Тема оформления Rusty' 2>/dev/null|tail -1||true);[[ -n "$dialog" ]]&&break;sleep .25;done
 [[ -n "$dialog" ]]||{ cat "$out/browser.log";exit 1; }
 xdotool windowraise "$dialog"; xdotool windowactivate --sync "$dialog"; sleep .5
 import -window "$dialog" "$out/theme-dialog.png"
}
start
open_theme
click_accessible 'Код цвета'
xdotool key ctrl+a
xdotool type '#42a5f5'
sleep .2
/usr/bin/python3 "$root/find-accessible.py" 'Код цвета' --text | grep -Fx '#42a5f5'
click_accessible 'Выбрать обои'
# Activate the native modal chooser before typing; Xvfb now has a window manager.
chooser=""
for _ in $(seq 1 30);do chooser=$(xdotool search --onlyvisible --name 'Выбрать картинку' 2>/dev/null|tail -1||true);[[ -n "$chooser" ]]&&break;sleep .25;done
[[ -n "$chooser" ]]||{ echo "File chooser did not open";exit 1; }
xdotool windowraise "$chooser";xdotool windowactivate --sync "$chooser"
sleep .5
xdotool key ctrl+l
xdotool type --clearmodifiers "$fixture"
xdotool key Return
sleep 1.4
# Some GTK versions keep the filename dialog open after accepting the location.
if xdotool search --onlyvisible --name 'Выбрать картинку' >/dev/null 2>&1;then
  xdotool key Return
  sleep .8
fi
if xdotool search --onlyvisible --name 'Выбрать картинку' >/dev/null 2>&1;then
  import -window root "$out/chooser-still-open.png"
  echo "File chooser did not close"; exit 1
fi
xdotool windowraise "$dialog";xdotool windowactivate --sync "$dialog"
import -window "$dialog" "$out/theme-selected.png"
click_accessible 'Применить'
sleep 1.2
conf="$XDG_DATA_HOME/rusty/appearance.conf"
grep -Fx 'accent=#42a5f5' "$conf"
grep -Fx 'wallpaper=1' "$conf"
test -s "$XDG_DATA_HOME/rusty/wallpaper.png"
import -window "$wid" "$out/custom-theme.png"
stop
if xdotool search --onlyvisible --name 'rusty$' >/dev/null 2>&1;then echo "Old Rusty window did not close";exit 1;fi
start
xdotool mousemove --window "$wid" 20 110
sleep .5
import -window "$wid" "$out/persisted-theme.png"
grep -Fx 'accent=#42a5f5' "$conf"
grep -Fx 'wallpaper=1' "$conf"
open_theme
click_accessible 'Сбросить'
sleep 1
grep -Fx 'accent=#ff935e' "$conf"
grep -Fx 'wallpaper=0' "$conf"
import -window "$wid" "$out/reset-theme.png"
if grep -E 'rusty appearance: CSS rejected|Theme parsing error' "$out/browser.log";then echo 'Inspect GTK diagnostics';exit 1;fi
echo 'Linux appearance: native settings and dialog, file picker, color, saved wallpaper, restart and reset verified.'
