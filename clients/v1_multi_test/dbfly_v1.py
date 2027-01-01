import json, urllib.request, urllib.error

class DbflyHttpError(Exception):
    def __init__(self, code, body):
        self.code = code
        super().__init__(f"HTTP {code}: {body}")

class DbflyV1:
    def __init__(self, base_url="http://127.0.0.1:8080", token="root_token"):
        self.base_url = base_url
        self.token = token

    def as_token(self, token): return DbflyV1(self.base_url, token)
    def cluster(self, a, p=None): return self._exec("cluster", a, p or {})
    def db(self, a, p=None): return self._exec("db", a, p or {})
    def tb(self, a, p=None): return self._exec("tb", a, p or {})
    def user(self, a, p=None): return self._exec("user", a, p or {})
    def row(self, a, p=None): return self._exec("row", a, p or {})
    def col(self, a, p=None): return self._exec("col", a, p or {})
    def field(self, a, p=None): return self._exec("field", a, p or {})
    def schema(self, a, p=None): return self._exec("schema", a, p or {})

    def _exec(self, target, action, payload):
        body = json.dumps({"token": self.token, "target": target, "action": action, "payload": payload}).encode()
        req = urllib.request.Request(f"{self.base_url}/v1/exec", data=body, method="POST", headers={"Content-Type": "application/json"})
        try:
            with urllib.request.urlopen(req) as r:
                return json.loads(r.read().decode())["data"]
        except urllib.error.HTTPError as e:
            raise DbflyHttpError(e.code, e.read().decode())
