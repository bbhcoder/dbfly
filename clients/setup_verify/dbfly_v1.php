<?php
class DbflyV1 {
    public function __construct(
        private string $baseUrl = 'http://127.0.0.1:8080',
        private string $token = 'root_token'
    ) {}

    public function setup(string $a, array $p = []): array { return $this->exec('setup', $a, $p); }
    public function row(string $a, array $p = []): array { return $this->exec('row', $a, $p); }

    private function exec(string $target, string $action, array $payload): array {
        $opts = [
            'http' => [
                'method' => 'POST',
                'header' => "Content-Type: application/json\r\n",
                'content' => json_encode(['token' => $this->token, 'target' => $target, 'action' => $action, 'payload' => (object)$payload]),
                'ignore_errors' => true,
            ]
        ];
        $raw = file_get_contents("{$this->baseUrl}/v1/exec", false, stream_context_create($opts));
        preg_match('/\d{3}/', $http_response_header[0] ?? '500', $m);
        $code = (int)($m[0] ?? 500);
        $data = json_decode($raw, true);
        if ($code >= 400) {
            throw new RuntimeException("HTTP {$code}: {$raw}", $code);
        }
        return $data['data'];
    }
}
