use dbfly::config::launcher::run_cluster;
use dbfly::config::RuntimeConfig;
use std::env;
use tokio::runtime::Builder;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cfg_path = env::var("DBFLY_CONFIG").unwrap_or_else(|_| "dbfly.toml".into());
    let mut cfg = RuntimeConfig::load_or_default(&cfg_path);
    if let Ok(v) = env::var("DBFLY_IDLE_SECS") {
        if let Ok(secs) = v.parse() { cfg.resources.idle_secs = secs; }
    }
    let rt = Builder::new_multi_thread()
        .worker_threads(cfg.resources.max_cpu_cores.max(1))
        .thread_name("dbfly-worker")
        .enable_all()
        .build()?;
    rt.block_on(run_cluster(cfg))
}
