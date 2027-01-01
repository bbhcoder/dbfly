#!/usr/bin/env bash
set -e
TS=$(date +%s)

node test_v1_node.js "$TS" &
NODE_PID=$!
sleep 0.7

php test_v1_php.php "$TS"
python3 test_v1_py.py "$TS"

wait $NODE_PID
echo "=== DBFLY V1 FULL MULTI-LANG / MULTI-CLUSTER / MULTI-DB / MULTI-TABLE / RBAC PASSED ==="
