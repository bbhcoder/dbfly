#!/usr/bin/env bash
set -e
rm -rf /tmp/dbfly_n1.toml /tmp/dbfly_n2.toml /tmp/dbfly_data_n1 /tmp/dbfly_data_n2

node step1_node.js
php step2_php.php

BIN=/mnt/work-pro/work/dbfly/target/release/dbfly
DBFLY_CONFIG=/tmp/dbfly_n1.toml "$BIN" > /tmp/dbfly_n1.log 2>&1 &
PID1=$!
DBFLY_CONFIG=/tmp/dbfly_n2.toml "$BIN" > /tmp/dbfly_n2.log 2>&1 &
PID2=$!

trap 'kill -INT $PID1 $PID2 2>/dev/null || true; wait $PID1 $PID2 2>/dev/null || true' EXIT
sleep 1

python3 step3_py_verify.py "$PID1" "$PID2"
echo "--- Node 1 Startup Log ---"
head -n 2 /tmp/dbfly_n1.log
echo "--- Node 2 Startup Log ---"
head -n 2 /tmp/dbfly_n2.log
