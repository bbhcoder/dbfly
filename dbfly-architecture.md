# dbfly Architecture & Design Decisions

This document explains **why** each core component of `dbfly` was designed this way.

---

## 1. Storage Engine: `fjall` (LSM-Tree) + Dual Row/Column Keys

* **Why `fjall`?** `fjall` is an embedded, pure-Rust LSM-Tree storage engine. It gives high sequential write throughput, zero external daemon dependencies, and direct programmatic control over its block cache size (`cache_size`).
* **Why dual `R|` and `C|` key prefixes?** Every mutation writes both a Row entry (`R|...`) for $O(1)$ point lookups and Column entries (`C|...`) for fast analytical column scans without deserializing entire rows. This delivers lightweight **HTAP** inside a single storage engine.

---

## 2. Multi-Tenant Auto-Idle with `moka`

* **Problem:** In multi-tenant SaaS workloads, most tenants are inactive most of the time. Keeping every tenant's hot data in RAM wastes memory.
* **Solution:** Each cluster tracks its last activity timestamp. A background watcher periodically transitions inactive clusters to `Idle` (evicting their `moka` cache to disk). The next incoming request transparently wakes the cluster (`Wake`) from `fjall`.

---

## 3. Hardware Resource Injection (`RuntimeConfig`)

* **CPU (`max_cpu_cores`):** Instead of `#[tokio::main]` defaults, `dbfly` manually constructs a Tokio multi-threaded runtime with `.worker_threads(max_cpu_cores)` and `.thread_name("dbfly-worker")`. This enforces an actual OS-level worker thread limit verifiable in `/proc/<pid>/task`.
* **RAM (`max_ram_mb`):** The configured RAM budget is divided across active nodes in the process, with 50% injected directly into `fjall`'s block cache and the rest left for `moka` caches and network buffers.

---

## 4. Single-Binary Multi-Node & Dual-Loopback Networking

* **Single-Binary Multi-Node (`src/config/launcher.rs`):** When `mode = "cluster"` and `nodes > 1`, one `dbfly` process spawns `N` isolated node instances with separate data directories (`data_dir/node-i`) and custom HTTP/gRPC ports, draining and flushing all nodes together on `Ctrl+C`.
* **Dual-Loopback (`127.0.0.1` + `[::1]`):** Listening simultaneously on IPv4 and IPv6 loopback keeps database ports completely closed to external internet traffic while allowing local services (Node.js, PHP, Python) to connect over either protocol seamlessly.

---

## 5. Edge Layer: Control Plane vs. Data Plane

To prevent network latency or coordination logic from blocking local sub-millisecond reads and writes, the Edge layer is split into two independent units:

* **`OrchestratorUnit` (Control Plane — `src/edge/orchestrator.rs`):** Owns topology state: registered peers, cluster-to-node routing table, sync rules, and peer health (Circuit Breaker). All changes are persisted to `edge_state.json` per node so topology survives restarts.
* **`OperationUnit` (Data Plane — `src/edge/operation.rs`):**
  * **Transparent Forwarding:** If a request targets a cluster routed to a remote peer, `OperationUnit` forwards it over HTTP while enforcing `MAX_HOPS = 2` to prevent routing loops.
  * **Asynchronous MutationEvent Bus:** Local writes return immediately after persisting to `fjall` and emit a lightweight `MutationEvent` onto an unbounded async channel. A background worker consumes this bus to execute inter-cluster sync and webhooks without adding latency to the main write path.