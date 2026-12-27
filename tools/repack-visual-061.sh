#!/usr/bin/env bash
# Reproducible, targeted visual-only AppImage repack. No browser code or settings are reset.
set -euo pipefail
cd "$(dirname "$0")/.."
base="$PWD/dist/rusty-0.6.0-x86_64.AppImage"
out="$PWD/dist/rusty-0.6.1-x86_64.AppImage"
echo "192c4b89ab7cc5c7276e6148ec4359a867702d3fa71098dbfc87c1f07535a5ad  $base" | sha256sum -c
chmod +x "$base"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
(cd "$tmp" && "$base" --appimage-extract >/dev/null)
cp linux/theme.css "$tmp/squashfs-root/usr/bin/theme.css"
cp linux/sky.svg "$tmp/squashfs-root/usr/bin/sky.svg"
# Source of the exact 0.6.0 Linux binary was not available. Its sole literal release
# marker is in read-only data beside the GitHub updater URL; update only that marker.
python3 - "$tmp/squashfs-root/usr/bin/rusty" <<'PY'
from pathlib import Path
import sys
p=Path(sys.argv[1]); b=p.read_bytes()
needle=b'https://github.com/Gamekompanet/Rusty/releases/latest/download/latest.txt0.6.0rusty-'
assert b.count(needle)==1 and b.count(b'0.6.0')==1
c=b.replace(needle,needle.replace(b'0.6.0',b'0.6.1'))
assert len(c)==len(b) and sum(x!=y for x,y in zip(b,c))==1
p.write_bytes(c)
PY
offset=$("$base" --appimage-offset)
head -c "$offset" "$base" > "$out"
"${MKSQUASHFS:-mksquashfs}" "$tmp/squashfs-root" "$tmp/root.squashfs" -noappend -all-root -comp gzip -processors 1 -no-progress >/dev/null
cat "$tmp/root.squashfs" >> "$out"
chmod +x "$out"
printf '0.6.1 %s\n' "$(sha256sum "$out" | cut -d' ' -f1)" > dist/latest.txt
