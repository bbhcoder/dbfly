const dbfly = require('./dbfly_v1');

async function main() {
  const cid = 'demo_ql_' + Date.now();
  const base = { cluster: cid, db: 'shop', tb: 'orders' };

  const items = [
    [1, 'Keyboard', 120, 'paid'],
    [2, 'Monitor', 850, 'paid'],
    [3, 'Mouse', 60, 'pending'],
    [4, 'Laptop', 2400, 'pending'],
  ];

  for (const [row, name, price, status] of items) {
    await dbfly.row('create', {
      ...base,
      row,
      fields: {
        name: { Text: name },
        price: { Int: price },
        status: { Text: status },
      },
    });
  }

  console.log('\n--- 1. query.SELECT (status=paid & price>=100, DESC) ---');
  const sel = await dbfly.query('SELECT', {
    ...base,
    where: [
      { col: 'status', op: 'eq', val: { Text: 'paid' } },
      { col: 'price', op: 'gte', val: { Int: 100 } },
    ],
    sort_by: 'price',
    order: 'desc',
  });
  console.log(JSON.stringify(sel, null, 2));

  console.log('\n--- 2. query.UPDATE (pending -> paid) & query.DELETE (price < 100) ---');
  const upd = await dbfly.query('UPDATE', {
    ...base,
    where: [{ col: 'status', op: 'eq', val: { Text: 'pending' } }],
    set: { status: { Text: 'paid' } },
  });
  const del = await dbfly.query('DELETE', {
    ...base,
    where: [{ col: 'price', op: 'lt', val: { Int: 100 } }],
  });
  console.log(JSON.stringify({ upd, del }, null, 2));

  console.log('\n--- 3. logs.table (Clean Array/JSON) ---');
  const logTb = await dbfly.logs('table', base);
  console.log(JSON.stringify(logTb, null, 2));

  console.log('\n--- 4. logs.col (price) ---');
  const logCol = await dbfly.logs('col', { ...base, col: 'price' });
  console.log(JSON.stringify(logCol, null, 2));

  console.log('\n--- 5. logs.schema ---');
  const logSchema = await dbfly.logs('schema', base);
  console.log(JSON.stringify(logSchema, null, 2));
}

main().catch((e) => {
  console.error(e);
  process.exit(1);
});
