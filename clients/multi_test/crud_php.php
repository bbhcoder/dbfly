<?php
function req(string $m, string $p, ?array $b = null): array {
    $opts = ['http' => ['method' => $m, 'header' => "Content-Type: application/json\r\n", 'ignore_errors' => true]];
    if ($b !== null) $opts['http']['content'] = json_encode($b);
    return json_decode(file_get_contents("http://127.0.0.1:8080$p", false, stream_context_create($opts)), true);
}

$cid = $argv[1];
req('POST', '/clusters', ['cluster_id' => $cid, 'cache_capacity' => 500]);
req('POST', "/clusters/$cid/tables", ['table_id' => 1, 'table_name' => 'posts']);
req('POST', "/clusters/$cid/tables/1/columns", ['name' => 'title', 'col_type' => 'text']);

req('POST', "/clusters/$cid/tables/1/rows", ['row_id' => 1, 'role' => 'editor', 'fields' => ['title' => ['Text' => 'v1']]]);
req('POST', "/clusters/$cid/tables/1/rows", ['row_id' => 1, 'role' => 'editor', 'fields' => ['title' => ['Text' => 'v2']]]);

$r = req('GET', "/clusters/$cid/tables/1/rows/1?role=editor");
assert($r['fields']['title']['Text'] === 'v2');

$del = req('DELETE', "/clusters/$cid/tables/1/rows/1");
assert($del['deleted'] === true);

$after = req('GET', "/clusters/$cid/tables/1/rows/1?role=editor");
assert($after['found'] === false);
echo "[PHP HTTP CRUD] PASS (Create -> Update -> Read -> Delete)\n";
