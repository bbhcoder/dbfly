<?php
require __DIR__ . '/dbfly.php';

$dbfly = new DbflyClient();
$cid = $argv[1];

$hrStaff = $dbfly->cluster($cid)->db('hr')->table('staff');
$finStaff = $dbfly->cluster($cid)->db('finance')->table('staff');

$hrStaff->row(1)->addField('name', ['Text' => 'Sara']);
$hrStaff->row(1)->addField('temp', ['Text' => 'x']);
$hrStaff->row(1)->delField('temp');

$finStaff->row(1)->addField('salary', ['Int' => 9000]);

$hrRow = $hrStaff->row(1)->get();
$finRow = $finStaff->row(1)->get();

assert($hrRow['fields']['name']['Text'] === 'Sara');
assert(!isset($hrRow['fields']['salary']));
assert($finRow['fields']['salary']['Int'] === 9000);
assert(!isset($finRow['fields']['name']));

echo "[PHP SDK] PASS (DB Isolation hr vs finance + delField)\n";
