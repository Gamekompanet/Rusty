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
cat > "$profile/www/index.html" <<'HTML'
<!doctype html><title>Rusty UI smoke OK</title>
<style>body{margin:0}button{width:100vw;height:100vh;background:#147968}</style>
<button onclick="this.requestFullscreen()">Local fullscreen test</button>
<script>
function report(){
 document.title='Rusty UI smoke OK '+(document.fullscreenElement?'player':'page')+' '+innerWidth+'x'+innerHeight
}
window.onresize=report;document.onfullscreenchange=report;report()
</script>
HTML
if [[ "${TEST_FULLSCREEN:-0}" == 1 ]]; then
  openbox --sm-disable > "$out/openbox.log" 2>&1 &
  sleep 1
fi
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
if [[ "${TEST_BOOKMARKS:-0}" == 1 ]]; then
  # Notebook action widgets are internal GTK children. Locate the actual
  # plus glyph on the fixed-size Xvfb screen, then use a physical click.
  tab_plus(){
    import -window "$wid" "$out/tabs-$1.png"
    convert "$out/tabs-$1.png" -crop 850x30+0+56 +repage -depth 8 gray:- |
      python3 -c '
import sys
pixels=sys.stdin.buffer.read()
assert len(pixels)==850*30
# Find the rightmost bright horizontal and vertical strokes in the header.
for x in range(843,100,-1):
 for y in range(4,26):
  if all(pixels[(y+i)*850+x]>100 and pixels[y*850+x+i]>100 for i in range(-4,5)):
   print(x,y+56)
   sys.exit(0)
raise SystemExit("Missing tab plus")'
  }
  read -r x1 y1 < <(tab_plus one)
  echo "Tab plus at $x1 $y1"
  (( x1 > 160 && x1 < 270 ))
  xdotool mousemove --window "$wid" "$x1" "$y1" click 1
  sleep 1
  read -r x2 y2 < <(tab_plus two)
  echo "Second tab plus at $x2 $y2"
  (( x2 > x1 + 100 && x2 < x1 + 240 ))
  xdotool key ctrl+w
  sleep .7
  read -r x3 y3 < <(tab_plus restored)
  (( x3 == x1 ))
fi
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
if [[ "${TEST_FULLSCREEN:-0}" == 1 ]]; then
  wait_view(){
    local expected="$1"
    for _ in $(seq 1 50); do
      title=$(xdotool getwindowname "$wid" || true)
      [[ "$title" == *"$expected"* ]] && return 0
      sleep .2
    done
    echo "Expected $expected, got $title"
    cat "$out/browser.log"
    exit 1
  }
  xdotool windowactivate --sync "$wid"
  sleep 1
  xdotool key F11
  wait_view 'page 1280x900'
  xdotool key F11
  wait_view 'page 1180x'
  xdotool mousemove --window "$wid" 460 320 click 1
  wait_view 'player 1280x900'
  import -window "$wid" "$out/fullscreen.png"
  xdotool key Escape
  wait_view 'page 1180x'
  echo 'F11, HTML fullscreen, full viewport and Escape verified'
fi
xdotool key ctrl+w
sleep 1
import -window "$wid" "$out/after-close.png"
identify "$out"/*.png
# Detect GTK parsing errors from the theme, not unrelated system warnings.
if grep -E 'Theme parsing error: theme.css|Theme parsing error: .*theme.css' "$out/browser.log"; then exit 1; fi
echo "GTK home, resize, tabs, local navigation and last-tab close tested."
