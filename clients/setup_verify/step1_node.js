const assert = require('assert');
const dbfly = require('../sdk/dbfly_v1');

async function main() {
  const res = await dbfly.setup('init', {
    path: '/tmp/dbfly_n1.toml',
    mode: 'cluster',
    node_id: 'node-1',
    nodes: 2,
    data_dir: '/tmp/dbfly_data_n1',
    http_addr: '127.0.0.1:18081',
    grpc_addr: '127.0.0.1:15051',
    max_cpu_cores: 1,
    max_ram_mb: 128,
    idle_secs: 30,
  });
  assert.strictEqual(res.saved, true);
  assert.strictEqual(res.config.resources.max_cpu_cores, 1);
  console.log('[Node] PASS: generated /tmp/dbfly_n1.toml (cpu=1, ram=128MB, port=18081)');
}
main().catch((e) => { console.error(e); process.exit(1); });
