const assert = require('assert');
const dbfly = require('../sdk/dbfly_v1');

async function main() {
  const ts = process.argv[2];
  const cEcom = `c_ecom_${ts}`;
  const cErp = `c_erp_${ts}`;

  const ws = new WebSocket(`ws://127.0.0.1:8080/ws/${cErp}/hr/employees`);
  const wsEvents = [];
  ws.onmessage = (ev) => {
    const parsed = JSON.parse(ev.data);
    wsEvents.push(parsed.kind);
    console.log('[WS Live PHP(c_erp/hr/employees) -> Node]:', parsed.kind);
  };

  await dbfly.user('create', { username: `ecom_admin_${ts}`, token: `tk_ecom_${ts}` });
  await dbfly.user('grant', { username: `ecom_admin_${ts}`, scope: cEcom, perm: 'admin' });

  await dbfly.user('create', { username: `hr_writer_${ts}`, token: `tk_hr_${ts}` });
  await dbfly.user('grant', { username: `hr_writer_${ts}`, scope: `${cErp}/hr`, perm: 'write' });

  await dbfly.user('create', { username: `ord_reader_${ts}`, token: `tk_ord_${ts}` });
  await dbfly.user('grant', { username: `ord_reader_${ts}`, scope: `${cEcom}/sales/orders`, perm: 'read' });

  const ecom = dbfly.as(`tk_ecom_${ts}`);
  await ecom.schema('apply', {
    cluster: cEcom, db: 'sales',
    schema: {
      version: 1,
      tables: [
        { name: 'orders', columns: [{ name: 'sku', col_type: 'text' }, { name: 'qty', col_type: 'int' }] },
        { name: 'invoices', columns: [{ name: 'ref', col_type: 'text' }] }
      ]
    }
  });

  await ecom.row('create', { cluster: cEcom, db: 'sales', tb: 'orders', row: 1, fields: { sku: { Text: 'LAPTOP-1' }, qty: { Int: 3 } } });
  await ecom.row('create', { cluster: cEcom, db: 'sales', tb: 'invoices', row: 1, fields: { ref: { Text: 'INV-99' } } });
  console.log('[Node v1] PASS (Users + Grants + Schema Apply + Multi-Table Write)');

  setTimeout(() => {
    assert(wsEvents.includes('row_updated'));
    assert(wsEvents.includes('field_up'));
    ws.close();
    console.log('[Node WS] PASS (Received live events from PHP cluster)');
    process.exit(0);
  }, 2500);
}
main().catch((e) => { console.error(e); process.exit(1); });
