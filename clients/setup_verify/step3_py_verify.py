import glob, json, sys, urllib.request

def exec_cmd(port, target, action, payload):
    body = json.dumps({"token": "root_token", "target": target, "action": action, "payload": payload}).encode()
    req = urllib.request.Request(f"http://127.0.0.1:{port}/v1/exec", data=body, method="POST", headers={"Content-Type": "application/json"})
    with urllib.request.urlopen(req, timeout=5) as r:
        return json.loads(r.read().decode())["data"]

def inspect_proc(pid):
    workers = 0
    for comm_path in glob.glob(f"/proc/{pid}/task/*/comm"):
        try:
            name = open(comm_path).read().strip()
            if "tokio-runtime-w" in name:
                workers += 1
        except OSError:
            pass
    rss_kb = 0
    for line in open(f"/proc/{pid}/status"):
        if line.startswith("VmRSS:"):
            rss_kb = int(line.split()[1])
    return workers, round(rss_kb / 1024, 2)

pid1, pid2 = int(sys.argv[1]), int(sys.argv[2])

for i in range(1, 201):
    exec_cmd(18081, "row", "create", {"cluster": "c_n1", "db": "d1", "tb": "t1", "row": i, "fields": {"v": {"Int": i}}})
    exec_cmd(18082, "row", "create", {"cluster": "c_n2", "db": "d2", "tb": "t2", "row": i, "fields": {"v": {"Int": i * 10}}})

r1 = exec_cmd(18081, "row", "get", {"cluster": "c_n1", "db": "d1", "tb": "t1", "row": 200})
r2 = exec_cmd(18082, "row", "get", {"cluster": "c_n2", "db": "d2", "tb": "t2", "row": 200})
assert r1["fields"]["v"]["Int"] == 200
assert r2["fields"]["v"]["Int"] == 2000

w1, ram1 = inspect_proc(pid1)
w2, ram2 = inspect_proc(pid2)
print(json.dumps({
    "node_1": {"pid": pid1, "port": 18081, "configured_cpu": 1, "actual_tokio_workers": w1, "ram_rss_mb": ram1, "limit_ram_mb": 128},
    "node_2": {"pid": pid2, "port": 18082, "configured_cpu": 3, "actual_tokio_workers": w2, "ram_rss_mb": ram2, "limit_ram_mb": 256},
}, indent=2))

assert w1 == 1, f"expected 1 worker for node1, got {w1}"
assert w2 == 3, f"expected 3 workers for node2, got {w2}"
assert ram1 < 128 and ram2 < 256
print("[Python] PASS: CPU worker limits (1 vs 3), RAM budgets, and 2-node isolation verified!")
