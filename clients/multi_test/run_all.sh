#!/usr/bin/env bash
set -e
TS=$(date +%s)
NODE_CID="proj_shop_${TS}"
PHP_CID="proj_blog_${TS}"
PY_CID="proj_analytics_${TS}"

node node_shop.js "$NODE_CID" "$PHP_CID" &
NODE_PID=$!
sleep 0.5

php php_blog.php "$PHP_CID"
python3 py_analytics.py "$PY_CID" "$PHP_CID"

wait $NODE_PID
echo "=== ALL 3 LANGUAGES & CLUSTERS VERIFIED ==="
