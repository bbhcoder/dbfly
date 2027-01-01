use crate::cluster::field_ops::table_id_for;
use crate::cluster::manager::ClusterManager;
use crate::cluster::types::Result;
use crate::storage::{RowData, RowId, TableId};

impl ClusterManager {
    pub fn create_index(
        &mut self,
        cluster_id: &str,
        db: &str,
        tb: &str,
        col: &str,
        role: &str,
    ) -> Result<usize> {
        let tid = table_id_for(db, tb);
        let fid = {
            let node = self.node_mut(cluster_id)?;
            node.ensure_awake()?;
            let c = node.registry.resolve_column(tid, col, role)?;
            let fid = c.field_id;
            node.registry.mark_indexed(tid, fid);
            fid
        };
        Ok(self.engine.build_index(cluster_id, tid, fid)?)
    }

    pub(crate) fn sync_index_put(
        &self,
        cluster_id: &str,
        tid: TableId,
        rid: RowId,
        old: Option<&RowData>,
        new: &RowData,
    ) -> Result<()> {
        let indexed = match self.clusters.get(cluster_id) {
            Some(n) => n.registry.indexed_fields_for(tid),
            None => return Ok(()),
        };
        for fid in indexed {
            if let Some(prev) = old.and_then(|r| r.get(&fid)) {
                self.engine.remove_index_entry(cluster_id, tid, fid, prev, rid)?;
            }
            if let Some(val) = new.get(&fid) {
                self.engine.put_index_entry(cluster_id, tid, fid, val, rid)?;
            }
        }
        Ok(())
    }

    pub(crate) fn sync_index_delete(
        &self,
        cluster_id: &str,
        tid: TableId,
        rid: RowId,
        old: Option<&RowData>,
    ) -> Result<()> {
        let indexed = match self.clusters.get(cluster_id) {
            Some(n) => n.registry.indexed_fields_for(tid),
            None => return Ok(()),
        };
        if let Some(prev_row) = old {
            for fid in indexed {
                if let Some(prev) = prev_row.get(&fid) {
                    self.engine.remove_index_entry(cluster_id, tid, fid, prev, rid)?;
                }
            }
        }
        Ok(())
    }
}
