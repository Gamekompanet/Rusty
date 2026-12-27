#!/usr/bin/env bash
# Build the Rust GTK appearance and encrypted vault module for the unchanged browser.
set -euo pipefail
cd "$(dirname "$0")/.."
base="$PWD/dist/rusty-0.6.5-x86_64.AppImage"
out="$PWD/dist/rusty-0.6.6-x86_64.AppImage"
echo "4aa6c8943f50bf3cfc8fb49272208ee840d734d00ec5321f4945d91a9753c075  $base" | sha256sum -c
chmod +x "$base"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
(cd "$tmp" && "$base" --appimage-extract >/dev/null)
python3 - "$tmp/squashfs-root/usr/bin/rusty" <<'PY'
from pathlib import Path
import sys
p=Path(sys.argv[1]);b=p.read_bytes()
needle=b'https://github.com/Gamekompanet/Rusty/releases/latest/download/latest.txt0.6.5rusty-'
assert b.count(needle)==1 and b.count(b'0.6.5')==1
c=b.replace(needle,needle.replace(b'0.6.5',b'0.6.6'))
assert len(c)==len(b) and sum(x!=y for x,y in zip(b,c))==1
p.write_bytes(c)
PY
offset=$("$base" --appimage-offset)
head -c "$offset" "$base" > "$out"
"${MKSQUASHFS:-mksquashfs}" "$tmp/squashfs-root" "$tmp/root.squashfs" -noappend -all-root -comp gzip -processors 1 -no-progress >/dev/null
cat "$tmp/root.squashfs" >> "$out"
chmod +x "$out"
printf '0.6.6 %s\n' "$(sha256sum "$out" | cut -d' ' -f1)" > dist/latest.txt

mkdir "$tmp/verify"
(cd "$tmp/verify" && "$out" --appimage-extract >/dev/null)
diff -qr "$tmp/squashfs-root" "$tmp/verify/squashfs-root"
