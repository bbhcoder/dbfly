#!/usr/bin/env bash
set -e
cd /mnt/work-pro/work/dbfly

echo "=== 1. RUST EMBEDDED BENCHMARK (RELEASE) ==="
cargo run --release --example bench_rust

echo "=== 2. BUILDING SERVER (RELEASE) ==="
cargo build --release --bin dbfly
rm -rf /tmp/dbfly_bench_v2
cat << 'TOML' > /tmp/dbfly_bench_v2.toml
mode = "single"
node_id = "bench-1"
nodes = 1
data_dir = "/tmp/dbfly_bench_v2"
http_port = 19090
grpc_port = 59090
bind_ipv4 = true
bind_ipv6 = false
[resources]
max_cpu_cores = 4
max_ram_mb = 512
idle_secs = 300
TOML

DBFLY_CONFIG=/tmp/dbfly_bench_v2.toml ./target/release/dbfly &
PID=$!
trap "kill $PID 2>/dev/null || true; rm -rf /tmp/dbfly_bench_v2 /tmp/dbfly_bench_v2.toml" EXIT
sleep 1.5

echo "=== 3. MULTI-LANGUAGE BENCHMARK (NODE + PHP + PYTHON) ==="
node clients/bench_v2/bench_node.js
php clients/bench_v2/bench_php.php
python3 clients/bench_v2/bench_py.py

echo "=== 4. SERVER MEMORY FOOTPRINT ==="
RSS_KB=$(ps -o rss= -p $PID | tr -d ' ')
echo "[SYS]  dbfly RSS after 10k x 20 cols + queries: $((RSS_KB / 1024)) MB (${RSS_KB} KB)"
