import json, sys, urllib.request

BASE = "http://127.0.0.1:8080"

def req(method, path, body=None):
    data = json.dumps(body).encode() if body is not None else None
    r = urllib.request.Request(BASE + path, data=data, method=method, headers={"Content-Type": "application/json"})
    with urllib.request.urlopen(r) as resp:
        return json.loads(resp.read().decode())

cid = sys.argv[1]
req("POST", "/clusters", {"cluster_id": cid, "cache_capacity": 500})
req("POST", f"/clusters/{cid}/tables", {"table_id": 1, "table_name": "metrics"})
req("POST", f"/clusters/{cid}/tables/1/columns", {"name": "ms", "col_type": "int"})

for i, v in [(1, 10), (2, 20), (3, 30)]:
    req("POST", f"/clusters/{cid}/tables/1/rows", {"row_id": i, "role": "analyst", "fields": {"ms": {"Int": v}}})

req("DELETE", f"/clusters/{cid}/tables/1/rows/2")
scan = req("GET", f"/clusters/{cid}/tables/1/columns/ms?role=analyst")
assert len(scan["entries"]) == 2
print("[Python HTTP CRUD] PASS (Bulk Create -> Delete -> Columnar Scan verified)")
