use crate::storage::engine::StorageEngine;
use crate::storage::types::Result;
use fjall::PartitionCreateOptions;

const META_PARTITION: &str = "__dbfly_meta__";
const AUTH_PARTITION: &str = "__dbfly_auth__";

impl StorageEngine {
    pub fn save_meta(&self, key: &str, bytes: &[u8]) -> Result<()> {
        let part = self
            .keyspace
            .open_partition(META_PARTITION, PartitionCreateOptions::default())?;
        part.insert(key.as_bytes(), bytes)?;
        Ok(())
    }

    pub fn load_all_meta(&self) -> Result<Vec<(String, Vec<u8>)>> {
        let part = self
            .keyspace
            .open_partition(META_PARTITION, PartitionCreateOptions::default())?;
        let mut out = Vec::new();
        for item in part.iter() {
            let (k, v) = item?;
            out.push((String::from_utf8_lossy(&k).to_string(), v.to_vec()));
        }
        Ok(out)
    }

    pub fn save_auth(&self, key: &str, bytes: &[u8]) -> Result<()> {
        let part = self
            .keyspace
            .open_partition(AUTH_PARTITION, PartitionCreateOptions::default())?;
        part.insert(key.as_bytes(), bytes)?;
        Ok(())
    }

    pub fn load_auth(&self, key: &str) -> Result<Option<Vec<u8>>> {
        let part = self
            .keyspace
            .open_partition(AUTH_PARTITION, PartitionCreateOptions::default())?;
        Ok(part.get(key.as_bytes())?.map(|v| v.to_vec()))
    }
}
