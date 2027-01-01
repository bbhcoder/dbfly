<?php
function req(string $m, string $p, ?array $b = null): array {
    $opts = ['http' => ['method' => $m, 'header' => "Content-Type: application/json\r\n", 'ignore_errors' => true]];
    if ($b !== null) $opts['http']['content'] = json_encode($b);
    return json_decode(file_get_contents("http://127.0.0.1:8080$p", false, stream_context_create($opts)), true);
}

$cid = $argv[1];
req('POST', '/clusters', ['cluster_id' => $cid, 'cache_capacity' => 300]);
req('POST', "/clusters/$cid/tables", ['table_id' => 1, 'table_name' => 'posts']);
$col = req('POST', "/clusters/$cid/tables/1/columns", ['name' => 'title', 'col_type' => 'text']);

req('POST', "/clusters/$cid/tables/1/rows", [
    'row_id' => 1, 'role' => 'editor',
    'fields' => ['title' => ['Text' => 'Hello dbfly']]
]);

req('POST', "/clusters/$cid/state", ['state' => 'idle']);
$row = req('GET', "/clusters/$cid/tables/1/rows/1?role=editor");
echo "[PHP HTTP] Blog Post (after idle): " . json_encode($row) . "\n";

$chk = req('POST', "/clusters/$cid/tables/1/pre-deploy-check", [
    'field_id' => $col['field_id'], 'change_kind' => 'type', 'target_value' => 'int'
]);
echo "[PHP HTTP] PreDeployCheck safe=" . ($chk['safe'] ? 'true' : 'false') . " failing=" . json_encode($chk['failing_row_ids']) . "\n";

req('POST', "/clusters/$cid/state", ['state' => 'disabled']);
echo "[PHP HTTP] Cluster disabled.\n";
