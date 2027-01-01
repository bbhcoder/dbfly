use crate::api::ws::event::DbEvent;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use tokio::sync::broadcast;

#[derive(Clone, Default)]
pub struct WsHub {
    channels: Arc<RwLock<HashMap<String, broadcast::Sender<DbEvent>>>>,
}

impl WsHub {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn subscribe(&self, topic: &str) -> broadcast::Receiver<DbEvent> {
        let mut map = self.channels.write().unwrap();
        let tx = map
            .entry(topic.to_string())
            .or_insert_with(|| broadcast::channel(256).0);
        tx.subscribe()
    }

    pub fn publish(&self, event: DbEvent) {
        let topics = [
            format!("{}", event.cluster_id),
            format!("{}/{}", event.cluster_id, event.db_name),
            format!("{}/{}/{}", event.cluster_id, event.db_name, event.table_name),
        ];
        let map = self.channels.read().unwrap();
        for topic in topics {
            if let Some(tx) = map.get(&topic) {
                let _ = tx.send(event.clone());
            }
        }
    }
}
