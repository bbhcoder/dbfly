const assert = require('assert');
const dbfly = require('./dbfly_v1');

async function main() {
  const cid = process.argv[2];
  const u1 = 'reader_' + cid;
  const u2 = 'writer_' + cid;

  await dbfly.user('create', { username: u1, token: u1 + '_tk' });
  await dbfly.user('grant', { username: u1, scope: `${cid}/sales/orders`, perm: 'read' });
  await dbfly.user('create', { username: u2, token: u2 + '_tk' });
  await dbfly.user('grant', { username: u2, scope: cid, perm: 'write' });

  const applied = await dbfly.schema('apply', { cluster: cid, db: 'sales' });
  assert.strictEqual(applied.applied, true);

  const writer = dbfly.as(u2 + '_tk');
  const reader = dbfly.as(u1 + '_tk');

  await writer.row('create', {
    cluster: cid, db: 'sales', tb: 'orders', row: 1,
    fields: { code: { Text: 'ORD-1' }, total: { Int: 1000 } }
  });
  await writer.field('up', {
    cluster: cid, db: 'sales', tb: 'orders', row: 1, col: 'total', val: { Int: 1450 }
  });

  const got = await reader.row('get', { cluster: cid, db: 'sales', tb: 'orders', row: 1 });
  assert.strictEqual(got.fields.total.Int, 1450);

  let denied = false;
  try {
    await reader.field('up', {
      cluster: cid, db: 'sales', tb: 'orders', row: 1, col: 'total', val: { Int: 1 }
    });
  } catch (e) {
    denied = e.message.includes('HTTP 403');
  }
  assert.strictEqual(denied, true);

  const pre = await dbfly.schema('precheck', {
    cluster: cid, db: 'sales',
    schema: { version: 5, tables: [{ name: 'orders', columns: [{ name: 'code', col_type: 'int' }] }] }
  });
  assert.strictEqual(pre.safe, false);

  const scan = await reader.col('scan', { cluster: cid, db: 'sales', tb: 'orders', col: 'total' });
  assert.strictEqual(scan.entries[0][1].Int, 1450);

  console.log('=== DBFLY V1.0-ALPHA LIVE TEST PASSED (8 TARGETS + RBAC + SCHEMA FILE) ===');
}

main().catch((e) => { console.error(e); process.exit(1); });
