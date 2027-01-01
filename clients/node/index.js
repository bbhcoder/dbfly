const path = require('path');
const grpc = require('@grpc/grpc-js');
const protoLoader = require('@grpc/proto-loader');

const protoPath = path.resolve(__dirname, '../../proto/dbfly.proto');
const def = protoLoader.loadSync(protoPath, { keepCase: true, longs: Number, enums: String, defaults: true, oneofs: true });
const dbfly = grpc.loadPackageDefinition(def).dbfly;
const client = new dbfly.Dbfly('127.0.0.1:50051', grpc.credentials.createInsecure());

const call = (method, req) => new Promise((res, rej) => {
  client[method](req, (err, data) => (err ? rej(err) : res(data)));
});

async function main() {
  const cid = 'node_proj_' + Date.now();
  await call('CreateCluster', { cluster_id: cid, cache_capacity: 500 });
  await call('CreateTable', { cluster_id: cid, table_id: 1, table_name: 'users' });
  const col = await call('AddColumn', { cluster_id: cid, table_id: 1, name: 'code', col_type: 'text' });

  await call('PutRow', {
    cluster_id: cid, table_id: 1, row_id: 1, role: 'admin',
    fields: { code: { text_val: 'INV-99' } }
  });

  await call('SetClusterState', { cluster_id: cid, state: 'idle' });

  const row = await call('GetRow', { cluster_id: cid, table_id: 1, row_id: 1, role: 'admin' });
  console.log('Node GetRow:', JSON.stringify(row));

  const scan = await call('ScanColumn', { cluster_id: cid, table_id: 1, col_name: 'code', role: 'admin' });
  console.log('Node ScanColumn:', JSON.stringify(scan));

  const check = await call('PreDeployCheck', {
    cluster_id: cid, table_id: 1, field_id: col.field_id,
    change_kind: 'type', target_value: 'int'
  });
  console.log('Node PreDeployCheck:', JSON.stringify(check));
}

main().catch((e) => { console.error(e); process.exit(1); });
