use crate::api::{build_router, AppState, DbflyServer, DbflyService, WsHub};
use crate::auth::AuthManager;
use crate::cluster::ClusterManager;
use crate::config::RuntimeConfig;
use crate::edge::OrchestratorUnit;
use crate::storage::StorageEngine;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::net::TcpListener;
use tokio::sync::watch;
use tokio::task::JoinHandle;
use tonic::transport::Server;

fn spawn_http(addr: SocketAddr, state: AppState, mut rx: watch::Receiver<bool>) -> JoinHandle<()> {
    tokio::spawn(async move {
        match TcpListener::bind(addr).await {
            Ok(listener) => {
                let _ = axum::serve(listener, build_router(state))
                    .with_graceful_shutdown(async move { let _ = rx.changed().await; }).await;
            }
            Err(e) => eprintln!("[http] skip {addr}: {e}"),
        }
    })
}

fn spawn_grpc(addr: SocketAddr, mgr: Arc<Mutex<ClusterManager>>, mut rx: watch::Receiver<bool>) -> JoinHandle<()> {
    tokio::spawn(async move {
        let svc = DbflyService::from_shared(mgr);
        let res = Server::builder()
            .add_service(DbflyServer::new(svc))
            .serve_with_shutdown(addr, async move { let _ = rx.changed().await; }).await;
        if let Err(e) = res { eprintln!("[grpc] skip {addr}: {e}"); }
    })
}

fn spawn_watcher(mgr: Arc<Mutex<ClusterManager>>, idle_secs: u64, mut rx: watch::Receiver<bool>) {
    tokio::spawn(async move {
        let max_idle = Duration::from_secs(idle_secs);
        let tick = Duration::from_secs((idle_secs / 2).clamp(1, 5));
        loop {
            tokio::select! {
                _ = tokio::time::sleep(tick) => {
                    if let Ok(mut m) = mgr.lock() {
                        if let Ok(idled) = m.idle_inactive_clusters(max_idle) {
                            if !idled.is_empty() { println!("[watcher] auto-idled: {:?}", idled); }
                        }
                    }
                }
                _ = rx.changed() => break,
            }
        }
    });
}

pub async fn run_cluster(cfg: RuntimeConfig) -> Result<(), Box<dyn std::error::Error>> {
    let count = if cfg.mode == "cluster" { cfg.nodes.max(1) } else { 1 };
    let ram_per_node = (cfg.resources.max_ram_mb / count as u64).max(64);
    let (tx_stop, rx_stop) = watch::channel(false);

    tokio::spawn(async move {
        let _ = tokio::signal::ctrl_c().await;
        println!("\n[shutdown] signal received, draining {count} node(s)...");
        let _ = tx_stop.send(true);
    });

    let mut managers = Vec::new();
    let mut handles = Vec::new();

    for i in 0..count {
        let nid = if count == 1 { cfg.node_id.clone() } else { format!("{}-{}", cfg.node_id, i + 1) };
        let dir = if count == 1 { cfg.data_dir.clone() } else { format!("{}/node-{}", cfg.data_dir, i + 1) };
        let hp = cfg.resolve_http_port(i);
        let gp = cfg.resolve_grpc_port(i);

        let engine = StorageEngine::open_with_budget(&dir, ram_per_node)?;
        let auth = Arc::new(Mutex::new(AuthManager::load_or_init(&engine)));
        let manager = Arc::new(Mutex::new(ClusterManager::new(engine)));
        let orch = OrchestratorUnit::load_or_init(&nid, PathBuf::from(&dir).join("edge_state.json"));
        let state = AppState::with_orchestrator(Arc::clone(&manager), auth, WsHub::new(), orch);

        spawn_watcher(Arc::clone(&manager), cfg.resources.idle_secs, rx_stop.clone());

        if cfg.bind_ipv4 {
            handles.push(spawn_http(format!("127.0.0.1:{hp}").parse()?, state.clone(), rx_stop.clone()));
            handles.push(spawn_grpc(format!("127.0.0.1:{gp}").parse()?, Arc::clone(&manager), rx_stop.clone()));
        }
        if cfg.bind_ipv6 {
            handles.push(spawn_http(format!("[::1]:{hp}").parse()?, state.clone(), rx_stop.clone()));
            handles.push(spawn_grpc(format!("[::1]:{gp}").parse()?, Arc::clone(&manager), rx_stop.clone()));
        }

        println!("dbfly [{nid}] http={hp} grpc={gp} ipv4={} ipv6={} ram_budget={ram_per_node}MB", cfg.bind_ipv4, cfg.bind_ipv6);
        managers.push(manager);
    }

    for h in handles { let _ = h.await; }
    for m in managers { if let Ok(mgr) = m.lock() { let _ = mgr.flush(); } }
    println!("[shutdown] all nodes flushed cleanly. bye!");
    Ok(())
}
