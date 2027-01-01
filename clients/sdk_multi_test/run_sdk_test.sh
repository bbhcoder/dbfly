#!/usr/bin/env bash
set -e
TS=$(date +%s)
NODE_CID="sdk_node_${TS}"
PHP_CID="sdk_php_${TS}"
PY_CID="sdk_py_${TS}"

node test_node.js "$NODE_CID" "$PHP_CID" &
NODE_PID=$!
sleep 0.5

php test_php.php "$PHP_CID"
python3 test_py.py "$PY_CID"

wait $NODE_PID
echo "=== ALL 3 SDKs, MULTI-CLUSTER & MULTI-DB ISOLATION PASSED ==="
