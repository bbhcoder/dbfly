#!/usr/bin/env bash
set -e
rm -rf /tmp/dbfly_edge_data
cat << 'TOML' > /tmp/dbfly_edge.toml
mode = "cluster"
node_id = "edge"
nodes = 2
data_dir = "/tmp/dbfly_edge_data"
http_port = 19081
grpc_port = 19051
http_ports = [19081, 19082]
grpc_ports = [19051, 19052]
bind_ipv4 = true
bind_ipv6 = true

[resources]
max_cpu_cores = 2
max_ram_mb = 256
idle_secs = 30
TOML

BIN=/mnt/work-pro/work/dbfly/target/release/dbfly
DBFLY_CONFIG=/tmp/dbfly_edge.toml "$BIN" > /tmp/dbfly_edge.log 2>&1 &
PID=$!
trap 'kill -INT $PID 2>/dev/null || true; wait $PID 2>/dev/null || true' EXIT
sleep 1

node verify_edge_live.js
