import json, time, urllib.request

def exec_cmd(target, action, payload):
    body = json.dumps({"token": "root_token", "target": target, "action": action, "payload": payload}).encode()
    req = urllib.request.Request("http://127.0.0.1:19090/v1/exec", data=body, headers={"Content-Type": "application/json"})
    with urllib.request.urlopen(req, timeout=30) as r:
        return json.loads(r.read().decode())["data"]

t1 = time.perf_counter()
sel = exec_cmd("query", "select", {
    "cluster": "bench", "db": "sales", "tb": "orders",
    "where": [{"col": "cat_id", "op": "eq", "val": {"Int": 1}}, {"col": "cat_id", "op": "eq", "val": {"Int": 2}}],
    "logic": "or", "limit": 100,
})
sel_ms = (time.perf_counter() - t1) * 1000

t2 = time.perf_counter()
agg = exec_cmd("query", "aggregate", {
    "cluster": "bench", "db": "sales", "tb": "orders", "op": "max", "col": "amount", "group_by": "cat_id",
})
agg_ms = (time.perf_counter() - t2) * 1000

t3 = time.perf_counter()
stats = exec_cmd("cluster", "stats", {"cluster": "bench"})
stats_ms = (time.perf_counter() - t3) * 1000

print(f"[PY]   SELECT (OR logic): {sel_ms:.1f} ms ({sel['count']} rows)")
print(f"[PY]   AGGREGATE (MAX + group_by 10k): {agg_ms:.1f} ms (groups: {len(agg)})")
print(f"[PY]   REPORT (cluster.stats): {stats_ms:.1f} ms (clusters: {len(stats.get('clusters', []))})")
