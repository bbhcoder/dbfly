<?php
function req(string $method, string $path, ?array $body = null): array {
    $opts = [
        'http' => [
            'method' => $method,
            'header' => "Content-Type: application/json\r\n",
            'ignore_errors' => true,
        ]
    ];
    if ($body !== null) {
        $opts['http']['content'] = json_encode($body);
    }
    $res = file_get_contents("http://127.0.0.1:8080" . $path, false, stream_context_create($opts));
    return json_decode($res, true);
}

$cid = 'php_proj_' . time();
req('POST', '/clusters', ['cluster_id' => $cid, 'cache_capacity' => 500]);
req('POST', "/clusters/$cid/tables", ['table_id' => 1, 'table_name' => 'orders']);
$col = req('POST', "/clusters/$cid/tables/1/columns", ['name' => 'tag', 'col_type' => 'text']);

req('POST', "/clusters/$cid/tables/1/rows", [
    'row_id' => 1,
    'role' => 'admin',
    'fields' => ['tag' => ['Text' => 'VIP']]
]);

req('POST', "/clusters/$cid/state", ['state' => 'idle']);

$row = req('GET', "/clusters/$cid/tables/1/rows/1?role=admin");
echo "PHP GetRow: " . json_encode($row) . "\n";

$scan = req('GET', "/clusters/$cid/tables/1/columns/tag?role=admin");
echo "PHP ScanColumn: " . json_encode($scan) . "\n";

$check = req('POST', "/clusters/$cid/tables/1/pre-deploy-check", [
    'field_id' => $col['field_id'],
    'change_kind' => 'type',
    'target_value' => 'int'
]);
echo "PHP PreDeployCheck: " . json_encode($check) . "\n";
