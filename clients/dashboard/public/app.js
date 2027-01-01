let token = '';

async function execCmd(target, action, payload = {}) {
  const t0 = performance.now();
  const r = await fetch('/api/exec', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ token, target, action, payload }),
  });
  const data = await r.json();
  const ms = (performance.now() - t0).toFixed(2);
  const srvMs = r.headers.get('X-Dbfly-Ms') || ms;
  return { ok: r.ok, status: r.status, ms, srvMs, data };
}

function render(title, res) {
  document.getElementById('statusLine').textContent =
    `${title} | HTTP ${res.status} | Server: ${res.srvMs} ms | Browser: ${res.ms} ms`;
  document.getElementById('logOut').textContent = JSON.stringify(res.data, null, 2);
}

async function login() {
  token = document.getElementById('tokenInput').value.trim();
  const res = await execCmd('cluster', 'report', {});
  if (!res.ok) {
    alert('Login failed: ' + JSON.stringify(res.data));
    return;
  }
  document.getElementById('loginBox').classList.add('hidden');
  document.getElementById('appBox').classList.remove('hidden');
  render('Login + Global Report', res);
}

function logout() {
  token = '';
  document.getElementById('appBox').classList.add('hidden');
  document.getElementById('loginBox').classList.remove('hidden');
}

function showTableTab() {
  document.getElementById('tableControls').classList.remove('hidden');
}

async function loadTab(tab) {
  document.getElementById('tableControls').classList.add('hidden');
  if (tab === 'clusters') {
    const res = await execCmd('cluster', 'report', {});
    render('Clusters & Global Stats', res);
  } else if (tab === 'users') {
    const res = await execCmd('user', 'report', {});
    render('Users & RBAC Report', res);
  }
}

async function loadTableInfo() {
  const cluster = document.getElementById('tbCluster').value.trim();
  const db = document.getElementById('tbDb').value.trim();
  const tb = document.getElementById('tbName').value.trim();
  const res = await execCmd('tb', 'info', { cluster, db, tb });
  render(`Table Info (${cluster}/${db}/${tb})`, res);
}

async function runBench() {
  document.getElementById('tableControls').classList.add('hidden');
  const cid = 'bench_' + Date.now();
  const n = 100;
  const tWrite0 = performance.now();
  for (let i = 1; i <= n; i++) {
    await execCmd('row', 'create', {
      cluster: cid, db: 'bench', tb: 'items', row: i,
      fields: { v: { Int: i } },
    });
  }
  const writeMs = performance.now() - tWrite0;

  const tRead0 = performance.now();
  for (let i = 1; i <= n; i++) {
    await execCmd('row', 'get', { cluster: cid, db: 'bench', tb: 'items', row: i });
  }
  const readMs = performance.now() - tRead0;

  const tScan0 = performance.now();
  const scan = await execCmd('col', 'scan', { cluster: cid, db: 'bench', tb: 'items', col: 'v' });
  const scanMs = performance.now() - tScan0;

  const summary = {
    iterations: n,
    write_total_ms: +writeMs.toFixed(2),
    write_avg_ms: +(writeMs / n).toFixed(2),
    read_cached_total_ms: +readMs.toFixed(2),
    read_cached_avg_ms: +(readMs / n).toFixed(2),
    columnar_scan_100_rows_ms: +scanMs.toFixed(2),
    scanned_count: scan.data?.data?.entries?.length || 0,
  };
  document.getElementById('statusLine').textContent = 'Benchmark Completed';
  document.getElementById('logOut').textContent = JSON.stringify(summary, null, 2);
}
