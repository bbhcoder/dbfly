class DbflyClient {
  constructor(baseUrl = 'http://127.0.0.1:8080', role = 'admin') {
    this.baseUrl = baseUrl;
    this.role = role;
  }

  cluster(cid) {
    return {
      db: (db) => ({
        table: (table) => ({
          row: (rowId) => ({
            addField: (col, val) => this._mut(cid, db, table, { op: 'add', role: this.role, row_id: rowId, col_name: col, value: val }),
            upField: (col, val) => this._mut(cid, db, table, { op: 'up', role: this.role, row_id: rowId, col_name: col, value: val }),
            delField: (col) => this._mut(cid, db, table, { op: 'del', role: this.role, row_id: rowId, col_name: col }),
            get: () => this._get(`/clusters/${cid}/dbs/${db}/tables/${table}/rows/${rowId}?role=${this.role}`),
          }),
          migrateField: (from, to, targetType) => this._mut(cid, db, table, {
            op: 'migrate', role: this.role, from_col: from, to_col: to, target_type: targetType
          }),
          scanColumn: (col) => this._get(`/clusters/${cid}/dbs/${db}/tables/${table}/columns/${col}?role=${this.role}`),
        }),
      }),
    };
  }

  async _mut(cid, db, table, body) {
    const r = await fetch(`${this.baseUrl}/clusters/${cid}/dbs/${db}/tables/${table}/fields`, {
      method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body),
    });
    return r.json();
  }

  async _get(path) {
    const r = await fetch(`${this.baseUrl}${path}`);
    return r.json();
  }
}

module.exports = new DbflyClient();
