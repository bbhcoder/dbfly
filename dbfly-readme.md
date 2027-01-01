# dbfly

A lightweight, single-binary, multi-tenant **HTAP** (Hybrid Row + Column) database engine written in Rust, designed for SaaS, Edge, and real-time workloads.

---

## Key Features

* **Hybrid Storage (HTAP):** Dual row (`R|`) and columnar (`C|`) persistence built on top of `fjall` (LSM-Tree) for fast point lookups and analytical column scans.
* **Multi-Tenant & Auto-Idle:** Per-cluster isolation backed by `moka` caching with automatic idle eviction and transparent wake-on-demand.
* **Hardware Resource Control:** Explicit CPU worker thread limit (`max_cpu_cores`) enforced at the Tokio runtime level (`dbfly-worker`) and RAM cache budgeting (`max_ram_mb`).
* **Single-Binary Multi-Node + Dual-Stack:** Launch 1 or `N` isolated nodes from a single binary, listening simultaneously on `127.0.0.1` (IPv4) and `[::1]` (IPv6) loopback interfaces.
* **Edge Layer (Control / Data Plane):**
  * `OrchestratorUnit` (Control Plane): Persistent peers, cluster-to-node routing table, sync rules, and peer health (`edge_state.json`).
  * `OperationUnit` (Data Plane): Transparent cross-node forwarding, loop prevention (`MAX_HOPS = 2`), and asynchronous inter-cluster sync & webhooks.
* **Built-in Batteries:** 3-level RBAC, dynamic schema evolution with `PreDeployCheck`, conditional `query` engine, structured `logs` export (`out_file`), WebSocket live events, HTTP + gRPC.

---

## Quick Start

```bash
cargo build --release
./target/release/dbfly
```

Default endpoints:

* **HTTP & WebSocket:** `127.0.0.1:8080` and `[::1]:8080`
* **gRPC:** `127.0.0.1:50051` and `[::1]:50051`
* **Default Root Token:** `root_token`

---

## Configuration (`dbfly.toml`)

You can edit `dbfly.toml` directly or manage it programmatically through the `setup` command (`dbfly.setup('init' | 'set' | 'get')`).

```toml
mode = "cluster"
node_id = "edge"
nodes = 2
data_dir = "./dbfly_data"
http_port = 8080
grpc_port = 50051
http_ports = [8080, 8081]
grpc_ports = [50051, 50052]
bind_ipv4 = true
bind_ipv6 = true

[resources]
max_cpu_cores = 2
max_ram_mb = 256
idle_secs = 60
```

Run with a specific config file:

```bash
DBFLY_CONFIG=./dbfly.toml ./target/release/dbfly
```

---

## Official SDKs (`clients/sdk/`)

Zero-dependency clients are available for **Node.js**, **PHP**, and **Python**:

* `clients/sdk/dbfly_v1.js`
* `clients/sdk/dbfly_v1.php`
* `clients/sdk/dbfly_v1.py`

### Node.js Example

```js
const dbfly = require('./clients/sdk/dbfly_v1');

await dbfly.row('create', {
  cluster: 'shop', db: 'sales', tb: 'orders', row: 1,
  fields: { item: { Text: 'SSD' }, price: { Int: 300 } }
});

const res = await dbfly.query('select', {
  cluster: 'shop', db: 'sales', tb: 'orders',
  where: { col: 'price', op: 'gte', val: { Int: 100 } }
});
```

### PHP Example

```php
<?php
require __DIR__ . '/clients/sdk/dbfly_v1.php';

$db = new DbflyV1('http://127.0.0.1:8080', 'root_token');
$db->row('create', [
    'cluster' => 'shop', 'db' => 'sales', 'tb' => 'orders', 'row' => 2,
    'fields' => ['item' => ['Text' => 'NVMe'], 'price' => ['Int' => 450]]
]);
```

### Python Example (IPv6 Loopback)

```python
from clients.sdk.dbfly_v1 import DbflyV1

db = DbflyV1("http://[::1]:8080", "root_token")
row = db.row("get", {"cluster": "shop", "db": "sales", "tb": "orders", "row": 1})
print(row)
```

---

## Edge Multi-Node Example

```js
const dbfly = require('./clients/sdk/dbfly_v1');
const n1 = dbfly.at('http://127.0.0.1:8080');

// 1. Register peer node
await n1.edge('peer.add', {
  node_id: 'edge-2',
  url: 'http://127.0.0.1:8081',
  secret: 'root_token'
});

// 2. Route remote cluster (enables transparent forwarding)
await n1.edge('route.set', { cluster: 'remote_crm', node_id: 'edge-2' });

// 3. Configure asynchronous inter-cluster sync
await n1.edge('sync.add', {
  id: 'mirror_orders',
  src_cluster: 'shop', src_db: 'sales', src_tb: 'orders',
  target_node: 'edge-2', target_cluster: 'analytics', target_db: 'bi', target_tb: 'orders',
  webhook_url: null
});
```

---

## Unified Command Targets (`/v1/exec`)

| Target | Actions |
| :--- | :--- |
| `cluster` | `create`, `list`, `stats`, `enable`, `idle`, `disable` |
| `db` / `tb` | `create`, `list`, `info` |
| `user` | `create`, `list`, `grant`, `revoke`, `report` |
| `row` | `create`, `get`, `update`, `delete` |
| `col` | `scan`, `add` |
| `field` | `add`, `up`, `del`, `migrate` |
| `schema` | `apply`, `precheck`, `version` |
| `query` | `select`, `update`, `delete` |
| `logs` | `cluster`, `db`, `table` (supports `out_file`) |
| `setup` | `init`, `get`, `set` |
| `edge` | `peer.add`, `peer.list`, `route.set`, `route.list`, `sync.add`, `status` |

---

## Testing

```bash
cargo test
```