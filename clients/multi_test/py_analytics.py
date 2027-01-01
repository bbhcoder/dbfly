import json, sys, urllib.request

BASE = "http://127.0.0.1:8080"

def req(method, path, body=None):
    data = json.dumps(body).encode() if body is not None else None
    r = urllib.request.Request(BASE + path, data=data, method=method, headers={"Content-Type": "application/json"})
    try:
        with urllib.request.urlopen(r) as resp:
            return resp.status, json.loads(resp.read().decode())
    except urllib.error.HTTPError as e:
        return e.code, json.loads(e.read().decode())

cid = sys.argv[1]
php_cid = sys.argv[2]

req("POST", "/clusters", {"cluster_id": cid, "cache_capacity": 1000})
req("POST", f"/clusters/{cid}/tables", {"table_id": 1, "table_name": "metrics"})
req("POST", f"/clusters/{cid}/tables/1/columns", {"name": "latency_ms", "col_type": "int"})

for i, val in enumerate([12, 18, 9], start=1):
    req("POST", f"/clusters/{cid}/tables/1/rows", {"row_id": i, "role": "analyst", "fields": {"latency_ms": {"Int": val}}})

_, scan = req("GET", f"/clusters/{cid}/tables/1/columns/latency_ms?role=analyst")
print("[Python HTTP] Columnar Scan:", json.dumps(scan))

code, err = req("GET", f"/clusters/{php_cid}/tables/1/rows/1?role=editor")
print(f"[Python HTTP] Isolation check on disabled PHP cluster -> HTTP {code}:", json.dumps(err))
