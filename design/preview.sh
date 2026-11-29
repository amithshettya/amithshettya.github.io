#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

cp design/variants/*.css assets/designs/

if [[ ! -x target/release/site ]]; then
  echo "Building release binary first..."
  cargo leptos build --release
fi

kill_port() {
  local p="$1"
  local pids
  pids="$(lsof -ti tcp:"$p" 2>/dev/null || true)"
  if [[ -n "$pids" ]]; then
    echo "$pids" | xargs kill 2>/dev/null || true
  fi
}

for p in 4174 4180 4181 4182 4183 4184 4185; do
  kill_port "$p"
done
sleep 1

SITE="$ROOT/target/site"
BIN="$ROOT/target/release/site"
export LEPTOS_SITE_ROOT="$SITE"
export LEPTOS_SITE_PKG_DIR="pkg"
export LEPTOS_OUTPUT_NAME="site"

LEPTOS_SITE_ADDR=127.0.0.1:4174 "$BIN" >/tmp/site-base.log 2>&1 &

i=0
for v in k l m n o; do
  port=$((4181 + i))
  i=$((i + 1))
  DESIGN_VARIANT="$v" LEPTOS_SITE_ADDR="127.0.0.1:$port" "$BIN" >"/tmp/site-$v.log" 2>&1 &
done

node design/review-server.mjs >/tmp/review.log 2>&1 &

for p in 4174 4180 4181 4182 4183 4184 4185; do
  for _ in $(seq 1 40); do
    if curl -s -o /dev/null "http://127.0.0.1:$p/"; then break; fi
    sleep 0.5
  done
done

echo "base     http://127.0.0.1:4174/"
echo "variant K http://127.0.0.1:4181/"
echo "variant L http://127.0.0.1:4182/"
echo "variant M http://127.0.0.1:4183/"
echo "variant N http://127.0.0.1:4184/"
echo "variant O http://127.0.0.1:4185/"
echo "review   http://127.0.0.1:4180/"
