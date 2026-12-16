#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
target=x86_64-pc-windows-gnullvm
cargo build --locked --release --target "$target" --bins
cd "target/$target/release"
for app in studio proximitycord; do
    objdump -p "$app.exe" > "$app.imports"
    objdump -h "$app.exe" > "$app.sections"
    grep -q 'file format pei-x86-64' "$app.imports"
    grep -q '\.rsrc' "$app.sections"
    if grep -qi 'DLL Name: libunwind.dll' "$app.imports"; then
        echo "Unexpected external LLVM runtime in $app" >&2
        exit 1
    fi
done
grep -q '(Windows GUI)' studio.imports
grep -q '(Windows CUI)' proximitycord.imports
cp studio.exe ProximityCord-Studio.exe
sha256sum ProximityCord-Studio.exe proximitycord.exe > SHA256SUMS
sha256sum -c SHA256SUMS
