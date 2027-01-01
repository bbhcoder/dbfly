<?php
require __DIR__ . '/dbfly_v1.php';
$db = new DbflyV1('http://127.0.0.1:8080', 'root_token');
$res = $db->setup('init', [
    'path' => '/tmp/dbfly_n2.toml',
    'mode' => 'cluster',
    'node_id' => 'node-2',
    'nodes' => 2,
    'data_dir' => '/tmp/dbfly_data_n2',
    'http_addr' => '127.0.0.1:18082',
    'grpc_addr' => '127.0.0.1:15052',
    'max_cpu_cores' => 3,
    'max_ram_mb' => 256,
    'idle_secs' => 30,
]);
assert($res['saved'] === true);
assert($res['config']['resources']['max_cpu_cores'] === 3);
echo "[PHP]  PASS: generated /tmp/dbfly_n2.toml (cpu=3, ram=256MB, port=18082)\n";
