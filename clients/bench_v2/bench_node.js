const URL = 'http://127.0.0.1:19090/v1/exec';

async function exec(target, action, payload) {
  const res = await fetch(URL, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ token: 'root_token', target, action, payload }),
  });
  const j = await res.json();
  if (!res.ok) throw new Error(JSON.stringify(j));
  return j.data;
}

function makeRow(i) {
  const f = {
    cat_id: { Int: i % 10 }, amount: { Int: (i * 17) % 1000 },
    score: { Float: (i % 100) * 0.5 }, active: { Bool: i % 2 === 0 }, code: { Text: `ORD-${i}` },
  };
  for (let c = 6; c <= 20; c++) f[`col_${c}`] = { Int: i + c };
  return f;
}

(async () => {
  await exec('cluster', 'create', { cluster: 'bench', cache_capacity: 20000 });
  const t0 = performance.now();
  for (let b = 0; b < 20; b++) {
    const ops = [];
    for (let k = 0; k < 500; k++) {
      const id = b * 500 + k + 1;
      ops.push({ op: 'put', db: 'sales', tb: 'orders', row: id, fields: makeRow(id) });
    }
    await exec('tx', 'commit', { cluster: 'bench', ops });
  }
  console.log(`[NODE] Seed 10k x 20 cols: ${(performance.now() - t0).toFixed(1)} ms`);

  const catOps = Array.from({ length: 10 }, (_, c) => ({
    op: 'put', db: 'meta', tb: 'cats', row: c + 1, fields: { id: { Int: c }, title: { Text: `Cat-${c}` } },
  }));
  await exec('tx', 'commit', { cluster: 'bench', ops: catOps });

  const t1 = performance.now();
  await exec('query', 'select', { cluster: 'bench', db: 'sales', tb: 'orders', where: [{ col: 'code', op: 'eq', val: { Text: 'ORD-7777' } }] });
  console.log(`[NODE] SELECT Point (NO INDEX):   ${(performance.now() - t1).toFixed(2)} ms`);

  await exec('index', 'create', { cluster: 'bench', db: 'sales', tb: 'orders', col: 'code' });
  await exec('index', 'create', { cluster: 'bench', db: 'sales', tb: 'orders', col: 'amount' });

  const t2 = performance.now();
  for (let i = 0; i < 50; i++) {
    await exec('query', 'select', { cluster: 'bench', db: 'sales', tb: 'orders', where: [{ col: 'code', op: 'eq', val: { Text: 'ORD-7777' } }] });
  }
  console.log(`[NODE] SELECT Point (WITH INDEX, 50x avg): ${((performance.now() - t2) / 50).toFixed(2)} ms/req`);

  const t3 = performance.now();
  const rng = await exec('query', 'select', {
    cluster: 'bench', db: 'sales', tb: 'orders',
    where: [{ col: 'amount', op: 'gte', val: { Int: 995 } }], order_by: 'amount', order: 'desc', limit: 50,
  });
  console.log(`[NODE] SELECT Range (WITH INDEX): ${(performance.now() - t3).toFixed(2)} ms (${rng.count} rows)`);

  const t4 = performance.now();
  const agg = await exec('query', 'aggregate', { cluster: 'bench', db: 'sales', tb: 'orders', op: 'sum', col: 'amount', group_by: 'cat_id' });
  console.log(`[NODE] AGGREGATE (Pushdown):      ${(performance.now() - t4).toFixed(2)} ms (${Object.keys(agg).length} groups)`);

  const t5 = performance.now();
  const joined = await exec('query', 'join', {
    cluster: 'bench', kind: 'inner', limit: 200,
    left: { db: 'sales', tb: 'orders', on: 'cat_id', where: [{ col: 'amount', op: 'gte', val: { Int: 990 } }] },
    right: { db: 'meta', tb: 'cats', on: 'id' },
  });
  console.log(`[NODE] JOIN (indexed filter):     ${(performance.now() - t5).toFixed(2)} ms (${joined.count} rows)`);
})();
