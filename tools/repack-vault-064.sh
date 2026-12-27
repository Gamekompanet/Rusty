#!/usr/bin/env bash
# Build the Rust GTK appearance and encrypted vault module for the unchanged browser.
set -euo pipefail
cd "$(dirname "$0")/.."
base="$PWD/dist/rusty-0.6.3-x86_64.AppImage"
out="$PWD/dist/rusty-0.6.4-x86_64.AppImage"
echo "e358a15a6c321469008d9460c0834213aa5dd38d9a0e37ced9b35dbc31b160fa  $base" | sha256sum -c
chmod +x "$base"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
(cd "$tmp" && "$base" --appimage-extract >/dev/null)
if [[ -n "${THEME_MODULE:-}" ]];then
  cp "$THEME_MODULE" "$tmp/squashfs-root/usr/bin/librusty_theme.so"
else
  cargo build --manifest-path linux/Cargo.toml --release --locked
  cp linux/target/release/librusty_theme.so "$tmp/squashfs-root/usr/bin/librusty_theme.so"
fi
cat > "$tmp/squashfs-root/AppRun" <<'APP'
#!/bin/sh
set -eu
base="${APPDIR:-$(dirname "$(readlink -f "$0")")}"
# Supported GTK3 module loading, scoped to this application's own process.
# The extension restores the prior GTK_MODULES before Rusty launches child processes.
if [ -f "$base/usr/bin/librusty_theme.so" ]; then
  export RUSTY_PREVIOUS_GTK_MODULES="${GTK_MODULES:-}"
  export RUSTY_APPEARANCE_MODULE=1
  export GTK_MODULES="$base/usr/bin/librusty_theme.so${GTK_MODULES:+:$GTK_MODULES}"
fi
exec "$base/usr/bin/rusty" "$@"
APP
chmod +x "$tmp/squashfs-root/AppRun"
python3 - "$tmp/squashfs-root/usr/bin/rusty" <<'PY'
from pathlib import Path
import sys
p=Path(sys.argv[1]);b=p.read_bytes()
needle=b'https://github.com/Gamekompanet/Rusty/releases/latest/download/latest.txt0.6.3rusty-'
assert b.count(needle)==1 and b.count(b'0.6.3')==1
c=b.replace(needle,needle.replace(b'0.6.3',b'0.6.4'))
assert len(c)==len(b) and sum(x!=y for x,y in zip(b,c))==1
p.write_bytes(c)
PY
offset=$("$base" --appimage-offset)
head -c "$offset" "$base" > "$out"
"${MKSQUASHFS:-mksquashfs}" "$tmp/squashfs-root" "$tmp/root.squashfs" -noappend -all-root -comp gzip -processors 1 -no-progress >/dev/null
cat "$tmp/root.squashfs" >> "$out"
chmod +x "$out"
printf '0.6.4 %s\n' "$(sha256sum "$out" | cut -d' ' -f1)" > dist/latest.txt
