const assert = require('assert');
const dbfly = require('../sdk/dbfly');

async function main() {
  const cid = process.argv[2];
  const phpCid = process.argv[3];
  const ws = new WebSocket(`ws://127.0.0.1:8080/ws/${phpCid}/hr/staff`);
  const events = [];
  ws.onmessage = (ev) => {
    const data = JSON.parse(ev.data);
    events.push(data.kind);
    console.log('[WS Live PHP(hr/staff) -> Node]:', ev.data);
  };

  const orders = dbfly.cluster(cid).db('shop').table('orders');
  await orders.row(1).addField('price', { Int: 500 });
  await orders.row(1).upField('price', { Int: 750 });
  await orders.migrateField('price', 'amount_str', 'text');

  const scan = await orders.scanColumn('amount_str');
  assert.strictEqual(scan.entries[0][1].Text, '750');
  console.log('[Node SDK] PASS:', JSON.stringify(scan));

  setTimeout(() => {
    assert(events.includes('field_add'));
    ws.close();
    process.exit(0);
  }, 2000);
}
main().catch((e) => { console.error(e); process.exit(1); });
