import json
import urllib.error
import urllib.request

class DbflyV1:
    def __init__(self, base_url="http://127.0.0.1:8080", token="root_token", timeout=10):
        self.base_url = base_url.rstrip("/")
        self.token = token
        self.timeout = timeout

    def as_token(self, token): return DbflyV1(self.base_url, token, self.timeout)
    def at(self, base_url): return DbflyV1(base_url, self.token, self.timeout)
    def cluster(self, action, payload=None): return self._exec("cluster", action, payload)
    def db(self, action, payload=None): return self._exec("db", action, payload)
    def tb(self, action, payload=None): return self._exec("tb", action, payload)
    def user(self, action, payload=None): return self._exec("user", action, payload)
    def row(self, action, payload=None): return self._exec("row", action, payload)
    def col(self, action, payload=None): return self._exec("col", action, payload)
    def field(self, action, payload=None): return self._exec("field", action, payload)
    def schema(self, action, payload=None): return self._exec("schema", action, payload)
    def query(self, action, payload=None): return self._exec("query", action, payload)
    def logs(self, action, payload=None): return self._exec("logs", action, payload)
    def setup(self, action, payload=None): return self._exec("setup", action, payload)
    def edge(self, action, payload=None): return self._exec("edge", action, payload)

    def _exec(self, target, action, payload=None):
        body = json.dumps({
            "token": self.token,
            "target": target,
            "action": action,
            "payload": payload or {},
        }).encode("utf-8")
        req = urllib.request.Request(
            f"{self.base_url}/v1/exec",
            data=body,
            method="POST",
            headers={"Content-Type": "application/json"},
        )
        try:
            with urllib.request.urlopen(req, timeout=self.timeout) as resp:
                return json.loads(resp.read().decode("utf-8"))["data"]
        except urllib.error.HTTPError as e:
            raise RuntimeError(f"HTTP {e.code}: {e.read().decode('utf-8')}") from e

dbfly = DbflyV1()
