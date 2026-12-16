#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
commit=a27255465f7c22389c6347a666dce4d70153e520
cargo build --locked --release --lib --target wasm32-unknown-unknown
if [ ! -d target/client ]; then
    git init -q target/client
    git -C target/client remote add origin https://github.com/Vendicated/Vencord.git
    git -C target/client fetch --depth 1 origin "$commit"
    git -C target/client checkout --detach "$commit"
fi
cd target/client
test "$(git rev-parse HEAD)" = "$commit"
pnpm install --frozen-lockfile
node ../../overlay.mjs
pnpm test:ts
pnpm build --dev
