const http = require('http');
const fs = require('fs');
const path = require('path');

const DBFLY_URL = 'http://127.0.0.1:8080/v1/exec';
const PORT = Number(process.env.PORT) || 3030;

const mime = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'application/javascript; charset=utf-8',
};

const server = http.createServer(async (req, res) => {
  if (req.method === 'POST' && req.url === '/api/exec') {
    let body = '';
    req.on('data', (chunk) => (body += chunk));
    req.on('end', async () => {
      const t0 = performance.now();
      try {
        const parsed = JSON.parse(body);
        const r = await fetch(DBFLY_URL, {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body,
        });
        const text = await r.text();
        const ms = (performance.now() - t0).toFixed(2);
        console.log(`[dbfly] ${parsed.target}.${parsed.action} -> HTTP ${r.status} (${ms} ms)`);
        res.writeHead(r.status, {
          'Content-Type': 'application/json',
          'X-Dbfly-Ms': ms,
        });
        res.end(text);
      } catch (err) {
        res.writeHead(502, { 'Content-Type': 'application/json' });
        res.end(JSON.stringify({ ok: false, error: err.message }));
      }
    });
    return;
  }

  const filePath = path.join(__dirname, 'public', req.url === '/' ? 'index.html' : req.url);
  if (fs.existsSync(filePath) && fs.statSync(filePath).isFile()) {
    const ext = path.extname(filePath);
    res.writeHead(200, { 'Content-Type': mime[ext] || 'text/plain' });
    fs.createReadStream(filePath).pipe(res);
    return;
  }

  res.writeHead(404);
  res.end('Not Found');
});

server.on('error', (err) => {
  console.error(`Server error on port ${PORT}:`, err.message);
  process.exit(1);
});

server.listen(PORT, '127.0.0.1', () => {
  console.log(`dbfly Dashboard running on http://127.0.0.1:${PORT}`);
});
