#!/usr/bin/env bash
# Windows-only visual/behavior release: Linux content stays identical except updater version.
set -euo pipefail
cd "$(dirname "$0")/.."
base="$PWD/dist/rusty-0.6.1-x86_64.AppImage"
out="$PWD/dist/rusty-0.6.2-x86_64.AppImage"
echo "efcad978d78ad5c70f79103e8dcc6aedb1bc5372ad3c165d1a7950d573b787e4  $base" | sha256sum -c
chmod +x "$base"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
(cd "$tmp" && "$base" --appimage-extract >/dev/null)
python3 - "$tmp/squashfs-root/usr/bin/rusty" <<'PY'
from pathlib import Path
import sys
p=Path(sys.argv[1]); b=p.read_bytes()
needle=b'https://github.com/Gamekompanet/Rusty/releases/latest/download/latest.txt0.6.1rusty-'
assert b.count(needle)==1 and b.count(b'0.6.1')==1
c=b.replace(needle,needle.replace(b'0.6.1',b'0.6.2'))
assert len(c)==len(b) and sum(x!=y for x,y in zip(b,c))==1
p.write_bytes(c)
PY
offset=$("$base" --appimage-offset)
head -c "$offset" "$base" > "$out"
"${MKSQUASHFS:-mksquashfs}" "$tmp/squashfs-root" "$tmp/root.squashfs" -noappend -all-root -comp gzip -processors 1 -no-progress >/dev/null
cat "$tmp/root.squashfs" >> "$out"
chmod +x "$out"
printf '0.6.2 %s\n' "$(sha256sum "$out" | cut -d' ' -f1)" > dist/latest.txt
