#!/usr/bin/env bash
# Actual local vault flow on a disposable profile.
set -euo pipefail
app=$(realpath "$1")
out=$(realpath -m "$2")
root=$(realpath "$(dirname "$0")")
mkdir -p "$out"
profile=$(mktemp -d)
export XDG_DATA_HOME="$profile/data" XDG_CONFIG_HOME="$profile/config" XDG_CACHE_HOME="$profile/cache" GDK_BACKEND=x11 NO_AT_BRIDGE=0
mkdir -p "$XDG_DATA_HOME" "$XDG_CONFIG_HOME" "$XDG_CACHE_HOME"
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
 read -r x y < <(/usr/bin/python3 "$root/find-accessible.py" "$@")
 xdotool mousemove "$x" "$y" click 1
 sleep .4
}
open_vault(){
 click_accessible 'Пароли' --exact
 sleep .4
}
fill(){
 click_accessible "$1" --editable --exact
 xdotool key ctrl+a
 xdotool type --clearmodifiers "$2"
}
master='Test only master passphrase 482'
start
open_vault
fill 'Мастер-пароль' "$master"
fill 'Повторите пароль' "$master"
click_accessible 'Создать' --exact
sleep 1
click_accessible 'Добавить' --exact
fill 'Название' 'Test record'
fill 'Электронная почта' 'fixture@example.test'
fill 'Пароль' 'fixture-only-secret'
fill 'Другие данные / заметка' 'test note'
click_accessible 'Сохранить' --exact
sleep .5
vault="$XDG_DATA_HOME/rusty/vault.bin"
test -s "$vault"
if grep -aFq 'fixture-only-secret' "$vault" || grep -aFq 'fixture@example.test' "$vault"; then echo 'Plaintext detected'; exit 1;fi
import -window root "$out/vault-list.png"
click_accessible 'Заблокировать' --exact
stop
start
open_vault
fill 'Мастер-пароль' 'incorrect password'
click_accessible 'Открыть' --exact
sleep .7
/usr/bin/python3 "$root/find-accessible.py" 'Неверный пароль'
fill 'Мастер-пароль' "$master"
click_accessible 'Открыть' --exact
sleep .8
click_accessible 'Открыть запись' --exact
click_accessible 'Показать пароль' --exact
/usr/bin/python3 "$root/find-accessible.py" 'Пароль' --editable --exact --text | grep -Fx 'fixture-only-secret'
/usr/bin/python3 "$root/find-accessible.py" 'Электронная почта' --editable --exact --text | grep -Fx 'fixture@example.test'
click_accessible 'Отмена' --exact
click_accessible 'Удалить' --exact
# Confirm deletion (dialog title is a different string).
click_accessible 'Удалить' --exact
sleep .5
/usr/bin/python3 "$root/find-accessible.py" 'Пока нет записей'
click_accessible 'Заблокировать' --exact
echo 'Linux native vault: master password, save, ciphertext, restart, wrong password, reveal, delete verified.'
