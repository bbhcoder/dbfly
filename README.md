# dbfly

A lightweight, single-binary, multi-tenant **HTAP** (Hybrid Row + Column) database engine written in Rust, designed for SaaS, Edge, and real-time workloads.

---

## Key Features

* **Hybrid Storage (HTAP):** Dual row (`R|`), columnar (`C|`), and sorted secondary index (`I|`) persistence built on top of `fjall` (LSM-Tree) for sub-millisecond point lookups and fast analytical scans.
* **Secondary Sorted Indexes ($O(\log N)$):** Ordered binary index encoding for `Int` (including negatives), `Float`, `Text`, and `Bool` supporting exact (`eq`) and range (`gt`, `gte`, `lt`, `lte`) queries with automatic index maintenance on writes and deletes.
* **MVCC Lock-Free Reads:** Snapshot-isolated `ClusterReadView` allows `SELECT`, `AGGREGATE`, and `JOIN` queries to execute concurrently without blocking writers.
* **Analytical & Relational Query Engine:**
  * `SELECT` with `AND` / `OR` filter logic, sorting (`order_by`, `desc`), pagination (`offset`, `limit`), and automatic index selection.
  * `AGGREGATE` (`count`, `sum`, `avg`, `min`, `max` + `group_by`) with **Columnar Pushdown**.
  * Cross-database `INNER` and `LEFT` `JOIN`.
* **Atomic Transactions (`tx.commit`):** Multi-operation atomic write batches with automatic rollback on validation or authorization errors.
* **Multi-Tenant & Auto-Idle:** Per-cluster isolation backed by `moka` caching with automatic idle eviction and transparent wake-on-demand.
* **Hardware Resource Control:** Explicit CPU worker thread limit (`max_cpu_cores`) enforced at the Tokio runtime level (`dbfly-worker`) and RAM cache budgeting (`max_ram_mb`).
* **Single-Binary Multi-Node + Dual-Stack:** Launch 1 or `N` isolated nodes from a single binary, listening simultaneously on `127.0.0.1` (IPv4) and `[::1]` (IPv6).
* **Edge Layer (Control / Data Plane + Sandbox):**
  * `OrchestratorUnit` (Control Plane): Persistent peers, cluster-to-node routing table, sync rules, and peer health (`edge_state.json`).
  * `OperationUnit` (Data Plane): Transparent cross-node forwarding, loop prevention (`MAX_HOPS = 2`), asynchronous inter-cluster sync & webhooks, and TTL-backed Edge Sandboxes.
* **Built-in Batteries:** 3-level RBAC, dynamic schema evolution with `PreDeployCheck`, structured `logs` export (`out_file`), WebSocket live events, HTTP + gRPC.

---

## Benchmarks

*Workload: 10,000 rows $\times$ 20 columns (200,000 cells), Release build, single node:*

| Operation | Rust Embedded | Node.js (HTTP) |
| :--- | :--- | :--- |
| **Seed 10k $\times$ 20 cols (`tx.commit`)** | 331 ms | 818 ms |
| **Point `EQ` (`code = 'ORD-7777'`, Indexed)** | **0.04 ms (36 \$\\mu\$s)** | **0.84 ms/req** |
| **Range `GTE` (`amount >= 990`, Indexed)** | **0.57 ms** | 2.56 ms |
| **AGGREGATE (`SUM` + `group_by` 10k, Pushdown)** | **8 ms** | 9.46 ms |
| **JOIN (`orders` $\times$ `cats`, Indexed)** | **4.92 ms** | 6.43 ms |
| **Build 3 Secondary Indexes (30k keys)** | 34 ms | — |
| **Memory Footprint (RSS)** | **95 MB** | — |

---

## Installation

### 1. Podman / Docker (OCI Image)

```bash
podman run -d --name dbfly \
  -p 8080:8080 -p 50051:50051 \
  -v dbfly-data:/var/lib/dbfly:Z \
  ghcr.io/bbhcoder/dbfly:latest
```

Rootless systemd integration for Podman (Quadlet) is provided in `packaging/podman/dbfly.container`.

### 2. Prebuilt Binaries & Packages (Linux / macOS / Windows)

Download `.deb`, `.rpm`, `.tar.gz`, or `.zip` archives from [GitHub Releases](https://github.com/bbhcoder/dbfly/releases), or install on Linux/macOS with:

```bash
curl -fsSL https://raw.githubusercontent.com/bbhcoder/dbfly/main/packaging/install.sh | bash
```

### 3. Build from Source

```bash
cargo build --release --bin dbfly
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

await dbfly.tx('commit', {
  cluster: 'shop',
  ops: [
    { op: 'put', db: 'sales', tb: 'orders', row: 1, fields: { item: { Text: 'SSD' }, price: { Int: 300 } } }
  ]
});

await dbfly.exec('index', 'create', { cluster: 'shop', db: 'sales', tb: 'orders', col: 'price' });

const res = await dbfly.query('select', {
  cluster: 'shop', db: 'sales', tb: 'orders',
  where: [{ col: 'price', op: 'gte', val: { Int: 100 } }],
  order_by: 'price', order: 'desc', limit: 50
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

## Unified Command Targets (`/v1/exec`)

| Target | Actions |
| :--- | :--- |
| `cluster` | `create`, `list`, `stats`, `enable`, `idle`, `disable` |
| `db` / `tb` | `create`, `list`, `info` |
| `user` | `create`, `list`, `grant`, `revoke`, `report` |
| `row` | `create`, `get`, `update`, `delete` |
| `col` | `scan`, `add` |
| `field` | `add`, `up`, `del`, `migrate` |
| `tx` | `commit` (atomic multi-op `put` / `delete`) |
| `index` | `create` (secondary sorted index) |
| `schema` | `apply`, `precheck`, `version` |
| `query` | `select`, `aggregate`, `join`, `update`, `delete` |
| `logs` | `cluster`, `db`, `table` (supports `out_file`) |
| `setup` | `init`, `get`, `set` |
| `edge` | `peer.add`, `peer.list`, `route.set`, `route.list`, `sync.add`, `sandbox.*`, `status` |

---

## Testing

```bash
cargo test
```
