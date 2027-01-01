const fs = require('fs');
const assert = require('assert');
const dbfly = require('../sdk/dbfly_v1');

const CLUSTERS = 4;
const ROWS_PER_CLUSTER = 2500;
const CONCURRENCY = 50;

async function runPool(tasks, limit) {
  let idx = 0;
  const workers = Array.from({ length: limit }, async () => {
    while (idx < tasks.length) {
      const i = idx++;
      await tasks[i]();
    }
  });
  await Promise.all(workers);
}

async function main() {
  const tag = 'stress_' + Date.now();
  fs.writeFileSync('/tmp/dbfly_stress_tag.txt', tag);
  const cids = Array.from({ length: CLUSTERS }, (_, i) => `${tag}_c${i + 1}`);

  const writeTasks = [];
  for (const cid of cids) {
    for (let r = 1; r <= ROWS_PER_CLUSTER; r++) {
      writeTasks.push(() =>
        dbfly.row('create', {
          cluster: cid, db: 'load', tb: 'events', row: r,
          fields: { seq: { Int: r }, tag: { Text: cid } },
        })
      );
    }
  }

  const tW0 = performance.now();
  await runPool(writeTasks, CONCURRENCY);
  const wMs = performance.now() - tW0;
  const total = CLUSTERS * ROWS_PER_CLUSTER;

  const readTasks = [];
  for (let i = 0; i < 1000; i++) {
    const cid = cids[i % CLUSTERS];
    const row = (i % ROWS_PER_CLUSTER) + 1;
    readTasks.push(async () => {
      const res = await dbfly.row('get', { cluster: cid, db: 'load', tb: 'events', row });
      assert.strictEqual(res.fields.seq.Int, row);
    });
  }

  const tR0 = performance.now();
  await runPool(readTasks, CONCURRENCY);
  const rMs = performance.now() - tR0;

  const tS0 = performance.now();
  const scan = await dbfly.col('scan', { cluster: cids[0], db: 'load', tb: 'events', col: 'seq' });
  const sMs = performance.now() - tS0;
  assert.strictEqual(scan.entries.length, ROWS_PER_CLUSTER);

  console.log(JSON.stringify({
    tag,
    total_rows_written: total,
    write_sec: +(wMs / 1000).toFixed(2),
    write_rows_per_sec: Math.round(total / (wMs / 1000)),
    read_1000_cached_ms: +rMs.toFixed(2),
    read_rows_per_sec: Math.round(1000 / (rMs / 1000)),
    columnar_scan_2500_rows_ms: +sMs.toFixed(2),
  }, null, 2));

  console.log('Waiting 6.5s for Auto-Idle Watcher...');
  await new Promise((res) => setTimeout(res, 6500));

  for (const cid of cids) {
    const st = await dbfly.cluster('status', { cluster: cid });
    assert.strictEqual(st.status, 'Idle');
  }
  console.log('=== STRESS TEST + AUTO-IDLE VERIFIED (ALL 4 CLUSTERS IDLE) ===');
}

main().catch((e) => { console.error(e); process.exit(1); });
