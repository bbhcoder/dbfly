const assert = require('assert');
const dbfly = require('../sdk/dbfly_v1');

const n1 = dbfly.at('http://127.0.0.1:19081');
const n2 = dbfly.at('http://127.0.0.1:19082');

async function main() {
  await n1.edge('peer.add', { node_id: 'edge-2', url: 'http://127.0.0.1:19082', secret: 'root_token' });
  await n1.edge('route.set', { cluster: 'remote_c', node_id: 'edge-2' });

  await n1.row('create', {
    cluster: 'remote_c', db: 'crm', tb: 'users', row: 10,
    fields: { name: { Text: 'Arsalan' }, role: { Text: 'architect' } },
  });

  const directOnN2 = await n2.row('get', { cluster: 'remote_c', db: 'crm', tb: 'users', row: 10 });
  assert.strictEqual(directOnN2.fields.name.Text, 'Arsalan');
  console.log('[1] PASS: Transparent Forwarding (wrote via Node-1 -> stored directly on Node-2)');

  await n1.edge('sync.add', {
    id: 'shop_to_analytics',
    src_cluster: 'shop', src_db: 'sales', src_tb: 'orders',
    target_node: 'edge-2', target_cluster: 'analytics', target_db: 'bi', target_tb: 'orders_mirror',
    webhook_url: null,
  });

  await n1.row('create', {
    cluster: 'shop', db: 'sales', tb: 'orders', row: 99,
    fields: { item: { Text: 'NVMe' }, price: { Int: 450 } },
  });

  await new Promise((r) => setTimeout(r, 150));

  const syncedOnN2 = await n2.row('get', { cluster: 'analytics', db: 'bi', tb: 'orders_mirror', row: 99 });
  assert.strictEqual(syncedOnN2.fields.item.Text, 'NVMe');
  assert.strictEqual(syncedOnN2.fields.price.Int, 450);
  console.log('[2] PASS: Inter-Cluster Async Sync (Node-1 shop -> Node-2 analytics)');

  const st = await n1.edge('status');
  console.log('[3] Node-1 Edge Status:', JSON.stringify(st));
}

main().catch((e) => { console.error(e); process.exit(1); });
