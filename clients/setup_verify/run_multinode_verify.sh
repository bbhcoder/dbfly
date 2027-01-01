#!/usr/bin/env bash
set -e
rm -rf /tmp/dbfly_cluster.toml /tmp/dbfly_cluster_data

node verify_multinode.js

BIN=/mnt/work-pro/work/dbfly/target/release/dbfly
DBFLY_CONFIG=/tmp/dbfly_cluster.toml "$BIN" > /tmp/dbfly_cluster.log 2>&1 &
PID=$!
trap 'kill -INT $PID 2>/dev/null || true; wait $PID 2>/dev/null || true' EXIT
sleep 1

php verify_ipv4.php
python3 verify_ipv6_and_hw.py "$PID"
echo "--- Cluster Startup Log ---"
cat /tmp/dbfly_cluster.log
