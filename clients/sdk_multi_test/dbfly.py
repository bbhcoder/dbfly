import json, urllib.request

class DbflyClient:
    def __init__(self, base_url="http://127.0.0.1:8080", role="admin"):
        self.base_url = base_url
        self.role = role

    def cluster(self, cid):
        return _Cluster(self, cid)

    def _mut(self, cid, db, table, body):
        body["role"] = self.role
        req = urllib.request.Request(
            f"{self.base_url}/clusters/{cid}/dbs/{db}/tables/{table}/fields",
            data=json.dumps(body).encode(),
            method="POST",
            headers={"Content-Type": "application/json"},
        )
        with urllib.request.urlopen(req) as r:
            return json.loads(r.read().decode())

    def _get(self, path):
        with urllib.request.urlopen(f"{self.base_url}{path}?role={self.role}") as r:
            return json.loads(r.read().decode())

class _Cluster:
    def __init__(self, c, cid): self.c, self.cid = c, cid
    def db(self, db): return _Db(self.c, self.cid, db)

class _Db:
    def __init__(self, c, cid, db): self.c, self.cid, self.db = c, cid, db
    def table(self, t): return _Table(self.c, self.cid, self.db, t)

class _Table:
    def __init__(self, c, cid, db, t): self.c, self.cid, self.db, self.t = c, cid, db, t
    def row(self, rid): return _Row(self.c, self.cid, self.db, self.t, rid)
    def migrate_field(self, src, dst, target_type):
        return self.c._mut(self.cid, self.db, self.t, {"op": "migrate", "from_col": src, "to_col": dst, "target_type": target_type})
    def scan_column(self, col):
        return self.c._get(f"/clusters/{self.cid}/dbs/{self.db}/tables/{self.t}/columns/{col}")

class _Row:
    def __init__(self, c, cid, db, t, rid): self.c, self.cid, self.db, self.t, self.rid = c, cid, db, t, rid
    def add_field(self, col, val): return self.c._mut(self.cid, self.db, self.t, {"op": "add", "row_id": self.rid, "col_name": col, "value": val})
    def up_field(self, col, val): return self.c._mut(self.cid, self.db, self.t, {"op": "up", "row_id": self.rid, "col_name": col, "value": val})
    def del_field(self, col): return self.c._mut(self.cid, self.db, self.t, {"op": "del", "row_id": self.rid, "col_name": col})
    def get(self): return self.c._get(f"/clusters/{self.cid}/dbs/{self.db}/tables/{self.t}/rows/{self.rid}")
