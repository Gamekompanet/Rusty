#!/usr/bin/env bash
# Preserve the complete Linux 0.6.4 application; update its existing version literal only.
set -euo pipefail
cd "$(dirname "$0")/.."
base="$PWD/dist/rusty-0.6.4-x86_64.AppImage"
out="$PWD/dist/rusty-0.6.5-x86_64.AppImage"
echo "c5593bb6986c86c2d072631157f1457125e7d7e0bdd50d911ff1ddc89c689a1e  $base" | sha256sum -c
chmod +x "$base"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
(cd "$tmp" && "$base" --appimage-extract >/dev/null)
python3 - "$tmp/squashfs-root/usr/bin/rusty" <<'PY'
from pathlib import Path
import sys
p=Path(sys.argv[1]);b=p.read_bytes()
needle=b'https://github.com/Gamekompanet/Rusty/releases/latest/download/latest.txt0.6.4rusty-'
assert b.count(needle)==1 and b.count(b'0.6.4')==1
c=b.replace(needle,needle.replace(b'0.6.4',b'0.6.5'))
assert len(c)==len(b) and sum(x!=y for x,y in zip(b,c))==1
p.write_bytes(c)
PY
offset=$("$base" --appimage-offset)
head -c "$offset" "$base" > "$out"
"${MKSQUASHFS:-mksquashfs}" "$tmp/squashfs-root" "$tmp/root.squashfs" -noappend -all-root -comp gzip -processors 1 -no-progress >/dev/null
cat "$tmp/root.squashfs" >> "$out"
chmod +x "$out"
printf '0.6.5 %s\n' "$(sha256sum "$out" | cut -d' ' -f1)" > dist/latest.txt
