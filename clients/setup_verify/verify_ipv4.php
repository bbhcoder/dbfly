<?php
require __DIR__ . '/dbfly_v1.php';
$n1 = new DbflyV1('http://127.0.0.1:19081', 'root_token');
$n1->row('create', ['cluster' => 'c_v4', 'db' => 'd1', 'tb' => 't1', 'row' => 1, 'fields' => ['proto' => ['Text' => 'ipv4']]]);
$got = $n1->row('get', ['cluster' => 'c_v4', 'db' => 'd1', 'tb' => 't1', 'row' => 1]);
assert($got['fields']['proto']['Text'] === 'ipv4');
echo "[PHP]  PASS: Node-1 verified over IPv4 (127.0.0.1:19081)\n";
