<?php
require __DIR__ . '/dbfly_v1.php';

$ts = $argv[1];
$cEcom = "c_ecom_{$ts}";
$cErp = "c_erp_{$ts}";
$hr = (new DbflyV1())->asToken("tk_hr_{$ts}");

$hr->row('create', ['cluster' => $cErp, 'db' => 'hr', 'tb' => 'employees', 'row' => 1, 'fields' => ['name' => ['Text' => 'Reza'], 'temp' => ['Text' => 'x']]]);
$hr->field('up', ['cluster' => $cErp, 'db' => 'hr', 'tb' => 'employees', 'row' => 1, 'col' => 'name', 'val' => ['Text' => 'Reza K']]);
$hr->field('del', ['cluster' => $cErp, 'db' => 'hr', 'tb' => 'employees', 'row' => 1, 'col' => 'temp']);
$hr->row('create', ['cluster' => $cErp, 'db' => 'hr', 'tb' => 'payroll', 'row' => 1, 'fields' => ['amount' => ['Int' => 5000]]]);

$emp = $hr->row('get', ['cluster' => $cErp, 'db' => 'hr', 'tb' => 'employees', 'row' => 1]);
assert($emp['fields']['name']['Text'] === 'Reza K' && !isset($emp['fields']['temp']));

$blockedDb = false;
try { $hr->row('create', ['cluster' => $cErp, 'db' => 'finance', 'tb' => 'ledger', 'row' => 1, 'fields' => ['x' => ['Int' => 1]]]); }
catch (RuntimeException $e) { $blockedDb = ($e->getCode() === 403); }
assert($blockedDb);

$blockedCluster = false;
try { $hr->row('get', ['cluster' => $cEcom, 'db' => 'sales', 'tb' => 'orders', 'row' => 1]); }
catch (RuntimeException $e) { $blockedCluster = ($e->getCode() === 403); }
assert($blockedCluster);

echo "[PHP v1] PASS (DB-level Write on 2 tables + 403 on other DB & Cluster)\n";
