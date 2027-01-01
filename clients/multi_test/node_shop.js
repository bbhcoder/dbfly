const path = require('path');
const grpc = require('../node/node_modules/@grpc/grpc-js');
const protoLoader = require('../node/node_modules/@grpc/proto-loader');

const protoPath = path.resolve(__dirname, '../../proto/dbfly.proto');
const def = protoLoader.loadSync(protoPath, { keepCase: true, longs: Number, enums: String, defaults: true, oneofs: true });
const dbfly = grpc.loadPackageDefinition(def).dbfly;
const client = new dbfly.Dbfly('127.0.0.1:50051', grpc.credentials.createInsecure());

const call = (m, req) => new Promise((res, rej) => client[m](req, (e, d) => (e ? rej(e) : res(d))));

async function main() {
  const cid = process.argv[2];
  const phpCid = process.argv[3];

  const ws = new WebSocket(`ws://127.0.0.1:8080/ws/${phpCid}/default/posts`);
  ws.onmessage = (ev) => console.log('[WS Live from PHP -> Node]:', ev.data);

  await call('CreateCluster', { cluster_id: cid, cache_capacity: 500 });
  await call('CreateTable', { cluster_id: cid, table_id: 1, table_name: 'orders' });
  await call('AddColumn', { cluster_id: cid, table_id: 1, name: 'total', col_type: 'int' });
  await call('PutRow', {
    cluster_id: cid, table_id: 1, row_id: 1, role: 'admin',
    fields: { total: { int_val: 9500 } }
  });

  const row = await call('GetRow', { cluster_id: cid, table_id: 1, row_id: 1, role: 'admin' });
  console.log('[Node gRPC] Shop Order:', JSON.stringify(row.fields));

  setTimeout(() => { ws.close(); process.exit(0); }, 2500);
}

main().catch((e) => { console.error(e); process.exit(1); });
