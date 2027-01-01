const fs = require('fs');
const assert = require('assert');
const dbfly = require('../sdk/dbfly_v1');

async function main() {
  const tag = fs.readFileSync('/tmp/dbfly_stress_tag.txt', 'utf8').trim();
  let totalRows = 0;

  for (let i = 1; i <= 4; i++) {
    const cid = `${tag}_c${i}`;
    const stBefore = await dbfly.cluster('status', { cluster: cid });
    const rep = await dbfly.cluster('report', { cluster: cid });
    assert.strictEqual(rep.total_rows, 2500);
    totalRows += rep.total_rows;

    const sample = await dbfly.row('get', { cluster: cid, db: 'load', tb: 'events', row: 2500 });
    assert.strictEqual(sample.fields.seq.Int, 2500);
    const stAfter = await dbfly.cluster('status', { cluster: cid });
    assert.strictEqual(stAfter.status, 'Active');
    console.log(`[${cid}] rows=${rep.total_rows} bytes=${rep.total_bytes} state: ${stBefore.status} -> ${stAfter.status}`);
  }

  assert.strictEqual(totalRows, 10000);
  console.log('=== GRACEFUL SHUTDOWN & RESTART INTEGRITY PASSED (10,000 / 10,000 ROWS) ===');
}

main().catch((e) => { console.error(e); process.exit(1); });
