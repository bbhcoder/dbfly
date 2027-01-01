const assert = require('assert');
const dbfly = require('../sdk/dbfly_v1');

async function main() {
  const res = await dbfly.setup('init', {
    path: '/tmp/dbfly_cluster.toml',
    mode: 'cluster',
    node_id: 'edge',
    nodes: 2,
    data_dir: '/tmp/dbfly_cluster_data',
    http_ports: [19081, 19082],
    grpc_ports: [19051, 19052],
    bind_ipv4: true,
    bind_ipv6: true,
    max_cpu_cores: 3,
    max_ram_mb: 256,
    idle_secs: 30,
  });
  assert.strictEqual(res.saved, true);
  console.log('[Node] PASS: /tmp/dbfly_cluster.toml created (2 nodes, ports 19081/19082, cpu=3, ipv4+ipv6)');
}
main().catch((e) => { console.error(e); process.exit(1); });
