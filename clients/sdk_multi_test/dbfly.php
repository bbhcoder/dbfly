<?php
class DbflyClient {
    public function __construct(
        private string $baseUrl = 'http://127.0.0.1:8080',
        private string $role = 'admin'
    ) {}

    public function cluster(string $cid): object {
        return new class($this, $cid) {
            public function __construct(private DbflyClient $c, private string $cid) {}
            public function db(string $db): object {
                return new class($this->c, $this->cid, $db) {
                    public function __construct(private DbflyClient $c, private string $cid, private string $db) {}
                    public function table(string $table): object {
                        return new class($this->c, $this->cid, $this->db, $table) {
                            public function __construct(private DbflyClient $c, private string $cid, private string $db, private string $t) {}
                            public function row(int $rid): object {
                                return new class($this->c, $this->cid, $this->db, $this->t, $rid) {
                                    public function __construct(private DbflyClient $c, private string $cid, private string $db, private string $t, private int $rid) {}
                                    public function addField(string $col, array $val): array {
                                        return $this->c->mut($this->cid, $this->db, $this->t, ['op' => 'add', 'row_id' => $this->rid, 'col_name' => $col, 'value' => $val]);
                                    }
                                    public function upField(string $col, array $val): array {
                                        return $this->c->mut($this->cid, $this->db, $this->t, ['op' => 'up', 'row_id' => $this->rid, 'col_name' => $col, 'value' => $val]);
                                    }
                                    public function delField(string $col): array {
                                        return $this->c->mut($this->cid, $this->db, $this->t, ['op' => 'del', 'row_id' => $this->rid, 'col_name' => $col]);
                                    }
                                    public function get(): array {
                                        return $this->c->get("/clusters/{$this->cid}/dbs/{$this->db}/tables/{$this->t}/rows/{$this->rid}");
                                    }
                                };
                            }
                            public function scanColumn(string $col): array {
                                return $this->c->get("/clusters/{$this->cid}/dbs/{$this->db}/tables/{$this->t}/columns/{$col}");
                            }
                        };
                    }
                };
            }
        };
    }

    public function mut(string $cid, string $db, string $t, array $body): array {
        $body['role'] = $this->role;
        $opts = ['http' => ['method' => 'POST', 'header' => "Content-Type: application/json\r\n", 'content' => json_encode($body), 'ignore_errors' => true]];
        return json_decode(file_get_contents("{$this->baseUrl}/clusters/$cid/dbs/$db/tables/$t/fields", false, stream_context_create($opts)), true);
    }

    public function get(string $path): array {
        return json_decode(file_get_contents("{$this->baseUrl}{$path}?role={$this->role}"), true);
    }
}
