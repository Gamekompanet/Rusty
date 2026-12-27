#!/usr/bin/env bash
# Build the user-owned Rust GTK appearance module and add it to the unchanged browser.
set -euo pipefail
cd "$(dirname "$0")/.."
base="$PWD/dist/rusty-0.6.2-x86_64.AppImage"
out="$PWD/dist/rusty-0.6.3-x86_64.AppImage"
echo "7bb870f54018a7b0112ad3ffee8d85741eeffaf039c5a26c81d836dc6751c3f3  $base" | sha256sum -c
chmod +x "$base"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
(cd "$tmp" && "$base" --appimage-extract >/dev/null)
if [[ -n "${THEME_MODULE:-}" ]];then
  cp "$THEME_MODULE" "$tmp/squashfs-root/usr/bin/librusty_theme.so"
else
  rustc --edition 2021 --crate-type cdylib -C opt-level=2 -C strip=symbols linux/theme_module.rs -o "$tmp/squashfs-root/usr/bin/librusty_theme.so"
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
needle=b'https://github.com/Gamekompanet/Rusty/releases/latest/download/latest.txt0.6.2rusty-'
assert b.count(needle)==1 and b.count(b'0.6.2')==1
c=b.replace(needle,needle.replace(b'0.6.2',b'0.6.3'))
assert len(c)==len(b) and sum(x!=y for x,y in zip(b,c))==1
p.write_bytes(c)
PY
offset=$("$base" --appimage-offset)
head -c "$offset" "$base" > "$out"
"${MKSQUASHFS:-mksquashfs}" "$tmp/squashfs-root" "$tmp/root.squashfs" -noappend -all-root -comp gzip -processors 1 -no-progress >/dev/null
cat "$tmp/root.squashfs" >> "$out"
chmod +x "$out"
printf '0.6.3 %s\n' "$(sha256sum "$out" | cut -d' ' -f1)" > dist/latest.txt
