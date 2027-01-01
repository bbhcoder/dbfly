pub mod launcher;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceConfig {
    pub max_cpu_cores: usize,
    pub max_ram_mb: u64,
    pub idle_secs: u64,
}

impl Default for ResourceConfig {
    fn default() -> Self {
        Self { max_cpu_cores: 2, max_ram_mb: 512, idle_secs: 60 }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeConfig {
    pub mode: String,
    pub node_id: String,
    pub nodes: usize,
    pub data_dir: String,
    pub http_port: u16,
    pub grpc_port: u16,
    #[serde(default)]
    pub http_ports: Vec<u16>,
    #[serde(default)]
    pub grpc_ports: Vec<u16>,
    #[serde(default = "default_true")]
    pub bind_ipv4: bool,
    #[serde(default = "default_true")]
    pub bind_ipv6: bool,
    #[serde(default)]
    pub resources: ResourceConfig,
}

fn default_true() -> bool { true }

impl Default for RuntimeConfig {
    fn default() -> Self {
        Self {
            mode: "single".into(),
            node_id: "node-1".into(),
            nodes: 1,
            data_dir: "./dbfly_data".into(),
            http_port: 8080,
            grpc_port: 50051,
            http_ports: Vec::new(),
            grpc_ports: Vec::new(),
            bind_ipv4: true,
            bind_ipv6: true,
            resources: ResourceConfig::default(),
        }
    }
}

impl RuntimeConfig {
    pub fn load_or_default(path: &str) -> Self {
        if !Path::new(path).exists() { return Self::default(); }
        fs::read_to_string(path).ok().and_then(|s| toml::from_str(&s).ok()).unwrap_or_default()
    }

    pub fn save(&self, path: &str) -> Result<(), String> {
        let body = toml::to_string_pretty(self).map_err(|e| e.to_string())?;
        fs::write(path, body).map_err(|e| e.to_string())
    }

    pub fn resolve_http_port(&self, idx: usize) -> u16 {
        self.http_ports.get(idx).copied().unwrap_or(self.http_port + idx as u16)
    }

    pub fn resolve_grpc_port(&self, idx: usize) -> u16 {
        self.grpc_ports.get(idx).copied().unwrap_or(self.grpc_port + idx as u16)
    }

    pub fn apply_patch(&mut self, p: &Value) {
        if let Some(v) = p.get("mode").and_then(|x| x.as_str()) { self.mode = v.into(); }
        if let Some(v) = p.get("node_id").and_then(|x| x.as_str()) { self.node_id = v.into(); }
        if let Some(v) = p.get("nodes").and_then(|x| x.as_u64()) { self.nodes = (v as usize).max(1); }
        if let Some(v) = p.get("data_dir").and_then(|x| x.as_str()) { self.data_dir = v.into(); }
        if let Some(v) = p.get("http_port").and_then(|x| x.as_u64()) { self.http_port = v as u16; }
        if let Some(v) = p.get("grpc_port").and_then(|x| x.as_u64()) { self.grpc_port = v as u16; }
        if let Some(arr) = p.get("http_ports").and_then(|x| x.as_array()) {
            self.http_ports = arr.iter().filter_map(|x| x.as_u64().map(|n| n as u16)).collect();
        }
        if let Some(arr) = p.get("grpc_ports").and_then(|x| x.as_array()) {
            self.grpc_ports = arr.iter().filter_map(|x| x.as_u64().map(|n| n as u16)).collect();
        }
        if let Some(v) = p.get("bind_ipv4").and_then(|x| x.as_bool()) { self.bind_ipv4 = v; }
        if let Some(v) = p.get("bind_ipv6").and_then(|x| x.as_bool()) { self.bind_ipv6 = v; }
        if let Some(v) = p.get("max_cpu_cores").and_then(|x| x.as_u64()) {
            self.resources.max_cpu_cores = (v as usize).max(1);
        }
        if let Some(v) = p.get("max_ram_mb").and_then(|x| x.as_u64()) {
            self.resources.max_ram_mb = v.max(64);
        }
        if let Some(v) = p.get("idle_secs").and_then(|x| x.as_u64()) {
            self.resources.idle_secs = v.max(1);
        }
    }
}
