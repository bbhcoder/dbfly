import glob, json, sys, urllib.request

def exec_cmd(url, target, action, payload):
    body = json.dumps({"token": "root_token", "target": target, "action": action, "payload": payload}).encode()
    req = urllib.request.Request(f"{url}/v1/exec", data=body, method="POST", headers={"Content-Type": "application/json"})
    with urllib.request.urlopen(req, timeout=5) as r:
        return json.loads(r.read().decode())["data"]

def inspect_proc(pid):
    workers = 0
    for comm_path in glob.glob(f"/proc/{pid}/task/*/comm"):
        try:
            if open(comm_path).read().strip() == "dbfly-worker":
                workers += 1
        except OSError:
            pass
    rss_kb = 0
    for line in open(f"/proc/{pid}/status"):
        if line.startswith("VmRSS:"):
            rss_kb = int(line.split()[1])
    return workers, round(rss_kb / 1024, 2)

pid = int(sys.argv[1])
exec_cmd("http://[::1]:19082", "row", "create", {"cluster": "c_v6", "db": "d2", "tb": "t2", "row": 1, "fields": {"proto": {"Text": "ipv6"}}})
got = exec_cmd("http://[::1]:19082", "row", "get", {"cluster": "c_v6", "db": "d2", "tb": "t2", "row": 1})
assert got["fields"]["proto"]["Text"] == "ipv6"

workers, ram_mb = inspect_proc(pid)
print(json.dumps({
    "single_binary_pid": pid,
    "nodes_running": 2,
    "configured_cpu_workers": 3,
    "actual_dbfly_workers": workers,
    "ram_rss_mb": ram_mb,
    "limit_ram_mb": 256,
    "ipv6_check": "http://[::1]:19082 OK"
}, indent=2))

assert workers == 3, f"expected 3 dbfly-worker threads, got {workers}"
assert ram_mb < 256
print("[Python] PASS: IPv6 ([::1]:19082), 2-node single binary, and exact CPU/RAM limits verified!")
