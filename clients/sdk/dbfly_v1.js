class DbflyV1 {
  constructor(baseUrl = 'http://127.0.0.1:8080', token = 'root_token') {
    this.baseUrl = baseUrl;
    this.token = token;
  }

  as(token) { return new DbflyV1(this.baseUrl, token); }
  at(baseUrl) { return new DbflyV1(baseUrl, this.token); }
  cluster(action, payload = {}) { return this._exec('cluster', action, payload); }
  db(action, payload = {}) { return this._exec('db', action, payload); }
  tb(action, payload = {}) { return this._exec('tb', action, payload); }
  user(action, payload = {}) { return this._exec('user', action, payload); }
  row(action, payload = {}) { return this._exec('row', action, payload); }
  col(action, payload = {}) { return this._exec('col', action, payload); }
  field(action, payload = {}) { return this._exec('field', action, payload); }
  schema(action, payload = {}) { return this._exec('schema', action, payload); }
  query(action, payload = {}) { return this._exec('query', action, payload); }
  logs(action, payload = {}) { return this._exec('logs', action, payload); }
  setup(action, payload = {}) { return this._exec('setup', action, payload); }
  edge(action, payload = {}) { return this._exec('edge', action, payload); }

  async _exec(target, action, payload) {
    const r = await fetch(`${this.baseUrl}/v1/exec`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ token: this.token, target, action, payload }),
    });
    const data = await r.json();
    if (!r.ok) throw new Error(`HTTP ${r.status}: ${JSON.stringify(data)}`);
    return data.data;
  }
}

module.exports = new DbflyV1();
