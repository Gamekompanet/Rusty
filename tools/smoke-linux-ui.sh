#!/usr/bin/env bash
# Real GTK/WebKit browser, isolated test profile and a local page.
set -euo pipefail
app=$(realpath "$1")
out=$(realpath -m "$2")
mkdir -p "$out"
profile=$(mktemp -d)
export XDG_DATA_HOME="$profile/data" XDG_CONFIG_HOME="$profile/config" XDG_CACHE_HOME="$profile/cache"
export GDK_BACKEND=x11
mkdir -p "$XDG_DATA_HOME" "$XDG_CONFIG_HOME" "$XDG_CACHE_HOME" "$profile/www"
printf '<!doctype html><title>Rusty UI smoke OK</title><p>Local page loaded</p>' > "$profile/www/index.html"
python3 -m http.server 18766 --bind 127.0.0.1 --directory "$profile/www" > "$out/server.log" 2>&1 &
server=$!
"$app" --appimage-extract-and-run > "$out/browser.log" 2>&1 &
pid=$!
cleanup(){ kill "$pid" "$server" 2>/dev/null || true; wait "$pid" "$server" 2>/dev/null || true; rm -rf "$profile"; }
trap cleanup EXIT
wid=""
for _ in $(seq 1 50); do
  wid=$(xdotool search --onlyvisible --name 'rusty' 2>/dev/null | tail -1 || true)
  [[ -n "$wid" ]] && break
  kill -0 "$pid" 2>/dev/null || { cat "$out/browser.log"; exit 1; }
  sleep .3
done
[[ -n "$wid" ]] || { cat "$out/browser.log"; exit 1; }
xdotool windowfocus --sync "$wid"
xdotool windowsize --sync "$wid" 1180 760
xdotool mousemove --window "$wid" 20 110
sleep 1
import -window "$wid" "$out/home-1180.png"
xdotool mousemove --window "$wid" 640 436
sleep 1.4
import -window "$wid" "$out/hover-1180.png"
xdotool mousemove --window "$wid" 20 110
xdotool windowsize --sync "$wid" 850 600
sleep 1
import -window "$wid" "$out/home-850.png"
xdotool key ctrl+t
sleep .5
xdotool key ctrl+w
sleep .5
xdotool windowsize --sync "$wid" 1180 760
xdotool key ctrl+l
xdotool type --clearmodifiers 'http://127.0.0.1:18766/'
xdotool key Return
for _ in $(seq 1 50); do
  title=$(xdotool getwindowname "$wid" 2>/dev/null || true)
  [[ "$title" == *"Rusty UI smoke OK"* ]] && break
  sleep .3
done
[[ "$title" == *"Rusty UI smoke OK"* ]] || { echo "Local page did not load, title=$title"; cat "$out/browser.log"; exit 1; }
if [[ "${TEST_BOOKMARKS:-0}" == 1 ]]; then
  click_named(){
    local pos
    pos=$(/usr/bin/python3 tools/find-accessible.py "$1" --exact)
    read -r x y <<< "$pos"
    xdotool mousemove --sync "$x" "$y" click 1
    sleep .5
  }
  click_named Закладки
  click_named Сохранить
  marks="$XDG_DATA_HOME/rusty/bookmarks.json"
  grep -F 'http://127.0.0.1:18766/' "$marks"
  click_named Закладки
  click_named Удалить
  grep -Fx '[]' "$marks"
fi
xdotool key ctrl+w
sleep 1
import -window "$wid" "$out/after-close.png"
identify "$out"/*.png
# Detect GTK parsing errors from the theme, not unrelated system warnings.
if grep -E 'Theme parsing error: theme.css|Theme parsing error: .*theme.css' "$out/browser.log"; then exit 1; fi
echo "GTK home, resize, tabs, local navigation and last-tab close tested."
