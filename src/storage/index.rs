use crate::storage::engine::StorageEngine;
use crate::storage::index_keys::{
    decode_index_row_id, encode_index_key, encode_index_type_prefix, encode_index_val_prefix,
    value_type_tag,
};
use crate::storage::snapshot::StorageSnapshot;
use crate::storage::types::{FieldId, FieldValue, Result, RowId, TableId};
use std::ops::Bound;

impl StorageEngine {
    pub fn build_index(&self, cluster_id: &str, table_id: TableId, field_id: FieldId) -> Result<usize> {
        let part = self.cluster_partition(cluster_id)?;
        let entries = self.scan_column(cluster_id, table_id, field_id)?;
        let mut batch = self.keyspace.batch();
        let mut count = 0;
        for (rid, val) in entries {
            if let Some(k) = encode_index_key(table_id, field_id, &val, rid) {
                batch.insert(&part, k, []);
                count += 1;
            }
        }
        batch.commit()?;
        Ok(count)
    }

    pub fn put_index_entry(&self, cluster_id: &str, table_id: TableId, field_id: FieldId, val: &FieldValue, row_id: RowId) -> Result<()> {
        if let Some(k) = encode_index_key(table_id, field_id, val, row_id) {
            let part = self.cluster_partition(cluster_id)?;
            part.insert(k, [])?;
        }
        Ok(())
    }

    pub fn remove_index_entry(&self, cluster_id: &str, table_id: TableId, field_id: FieldId, val: &FieldValue, row_id: RowId) -> Result<()> {
        if let Some(k) = encode_index_key(table_id, field_id, val, row_id) {
            let part = self.cluster_partition(cluster_id)?;
            part.remove(k)?;
        }
        Ok(())
    }
}

impl StorageSnapshot {
    pub fn index_eq(&self, table_id: TableId, field_id: FieldId, val: &FieldValue) -> Result<Vec<RowId>> {
        let Some(prefix) = encode_index_val_prefix(table_id, field_id, val) else {
            return Ok(Vec::new());
        };
        let mut ids = Vec::new();
        for item in self.inner.prefix(prefix) {
            let (k, _) = item.map_err(fjall::Error::from)?;
            ids.push(decode_index_row_id(&k)?);
        }
        Ok(ids)
    }

    pub fn index_range(
        &self,
        table_id: TableId,
        field_id: FieldId,
        val: &FieldValue,
        is_lower: bool,
        inclusive: bool,
    ) -> Result<Vec<RowId>> {
        let Some(tag) = value_type_tag(val) else { return Ok(Vec::new()); };
        let Some(prefix) = encode_index_val_prefix(table_id, field_id, val) else { return Ok(Vec::new()); };
        let Some(max_key) = encode_index_key(table_id, field_id, val, u64::MAX) else { return Ok(Vec::new()); };

        let (start, end) = if is_lower {
            let s = if inclusive { Bound::Included(prefix) } else { Bound::Excluded(max_key) };
            let e = Bound::Excluded(encode_index_type_prefix(table_id, field_id, tag + 1));
            (s, e)
        } else {
            let s = Bound::Included(encode_index_type_prefix(table_id, field_id, tag));
            let e = if inclusive { Bound::Included(max_key) } else { Bound::Excluded(prefix) };
            (s, e)
        };

        let mut ids = Vec::new();
        for item in self.inner.range((start, end)) {
            let (k, _) = item.map_err(fjall::Error::from)?;
            ids.push(decode_index_row_id(&k)?);
        }
        Ok(ids)
    }
}
