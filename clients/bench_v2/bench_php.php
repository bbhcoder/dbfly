<?php
function exec_cmd(string $target, string $action, array $payload): array {
    $ctx = stream_context_create(['http' => [
        'method' => 'POST',
        'header' => "Content-Type: application/json\r\n",
        'content' => json_encode(['token' => 'root_token', 'target' => $target, 'action' => $action, 'payload' => (object)$payload]),
    ]]);
    return json_decode(file_get_contents('http://127.0.0.1:19090/v1/exec', false, $ctx), true)['data'];
}

$t1 = microtime(true);
$sel = exec_cmd('query', 'select', [
    'cluster' => 'bench', 'db' => 'sales', 'tb' => 'orders',
    'where' => [['col' => 'amount', 'op' => 'gte', 'val' => ['Int' => 980]]],
    'order_by' => 'amount', 'order' => 'desc', 'limit' => 50,
]);
$selMs = round((microtime(true) - $t1) * 1000, 1);

$t2 = microtime(true);
$agg = exec_cmd('query', 'aggregate', [
    'cluster' => 'bench', 'db' => 'sales', 'tb' => 'orders',
    'op' => 'avg', 'col' => 'amount', 'group_by' => 'cat_id',
]);
$aggMs = round((microtime(true) - $t2) * 1000, 1);

$t3 = microtime(true);
$joined = exec_cmd('query', 'join', [
    'cluster' => 'bench', 'kind' => 'inner', 'limit' => 100,
    'left' => ['db' => 'sales', 'tb' => 'orders', 'on' => 'cat_id', 'where' => [['col' => 'cat_id', 'op' => 'eq', 'val' => ['Int' => 5]]]],
    'right' => ['db' => 'meta', 'tb' => 'cats', 'on' => 'id'],
]);
$joinMs = round((microtime(true) - $t3) * 1000, 1);

echo "[PHP]  SELECT (gte 980 + order_by): {$selMs} ms ({$sel['count']} rows)\n";
echo "[PHP]  AGGREGATE (AVG + group_by 10k): {$aggMs} ms (groups: " . count($agg) . ")\n";
echo "[PHP]  JOIN (orders x cats): {$joinMs} ms ({$joined['count']} rows)\n";
