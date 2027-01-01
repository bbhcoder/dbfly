const path = require('path');
const assert = require('assert');
const grpc = require('../node/node_modules/@grpc/grpc-js');
const protoLoader = require('../node/node_modules/@grpc/proto-loader');

const protoPath = path.resolve(__dirname, '../../proto/dbfly.proto');
const def = protoLoader.loadSync(protoPath, { keepCase: true, longs: Number, enums: String, defaults: true, oneofs: true });
const client = new (grpc.loadPackageDefinition(def).dbfly.Dbfly)('127.0.0.1:50051', grpc.credentials.createInsecure());
const call = (m, req) => new Promise((res, rej) => client[m](req, (e, d) => (e ? rej(e) : res(d))));

async function main() {
  const cid = process.argv[2];
  await call('CreateCluster', { cluster_id: cid, cache_capacity: 500 });
  await call('CreateTable', { cluster_id: cid, table_id: 1, table_name: 'orders' });
  await call('AddColumn', { cluster_id: cid, table_id: 1, name: 'total', col_type: 'int' });
  await call('AddColumn', { cluster_id: cid, table_id: 1, name: 'note', col_type: 'text' });

  await call('PutRow', { cluster_id: cid, table_id: 1, row_id: 1, role: 'admin', fields: { total: { int_val: 100 }, note: { text_val: 'first' } } });
  let r = await call('GetRow', { cluster_id: cid, table_id: 1, row_id: 1, role: 'admin' });
  assert.strictEqual(r.fields.total.int_val, 100);

  await call('PutRow', { cluster_id: cid, table_id: 1, row_id: 1, role: 'admin', fields: { total: { int_val: 250 } } });
  let scanNote = await call('ScanColumn', { cluster_id: cid, table_id: 1, col_name: 'note', role: 'admin' });
  assert.strictEqual(scanNote.entries.length, 0);

  let del = await call('DeleteRow', { cluster_id: cid, table_id: 1, row_id: 1 });
  assert.strictEqual(del.deleted, true);

  let afterDel = await call('GetRow', { cluster_id: cid, table_id: 1, row_id: 1, role: 'admin' });
  assert.strictEqual(afterDel.found, false);
  console.log('[Node gRPC CRUD] PASS (Create -> Read -> Update+StaleCleanup -> Delete)');
}
main().catch((e) => { console.error(e); process.exit(1); });
