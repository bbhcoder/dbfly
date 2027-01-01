use crate::cluster::field_ops::table_id_for;
use crate::cluster::manager::ClusterManager;
use crate::cluster::query::types::{matches_cond, FilterCond, FilterLogic};
use crate::cluster::read_view::ClusterReadView;
use crate::cluster::types::Result;
use crate::storage::{RowId, TableId};
use std::collections::HashSet;

impl ClusterReadView {
    pub(crate) fn filter_row_ids(
        &self,
        tid: TableId,
        role: &str,
        conds: &[FilterCond],
        logic: FilterLogic,
    ) -> Result<Option<HashSet<RowId>>> {
        if conds.is_empty() {
            return Ok(None);
        }
        let mut acc: Option<HashSet<RowId>> = None;
        for c in conds {
            let matched: HashSet<RowId> = match self.try_index_filter(tid, &c.col, role, &c.op, &c.val)? {
                Some(ids) => ids.into_iter().collect(),
                None => self
                    .scan_column(tid, &c.col, role)?
                    .into_iter()
                    .filter(|(_, v)| matches_cond(v, &c.op, &c.val))
                    .map(|(rid, _)| rid)
                    .collect(),
            };
            acc = Some(match acc {
                None => matched,
                Some(prev) => match logic {
                    FilterLogic::And => prev.intersection(&matched).copied().collect(),
                    FilterLogic::Or => prev.union(&matched).copied().collect(),
                },
            });
        }
        Ok(Some(acc.unwrap_or_default()))
    }

    pub(crate) fn matching_row_ids(
        &self,
        tid: TableId,
        role: &str,
        conds: &[FilterCond],
        logic: FilterLogic,
    ) -> Result<Vec<RowId>> {
        if conds.is_empty() {
            return self.list_table_row_ids(tid);
        }
        let set = self.filter_row_ids(tid, role, conds, logic)?.unwrap_or_default();
        let mut ids: Vec<RowId> = set.into_iter().collect();
        ids.sort_unstable();
        Ok(ids)
    }
}

impl ClusterManager {
    pub(crate) fn matching_row_ids(
        &mut self,
        cid: &str,
        db: &str,
        tb: &str,
        role: &str,
        conds: &[FilterCond],
        logic: FilterLogic,
    ) -> Result<Vec<RowId>> {
        let tid = table_id_for(db, tb);
        let view = self.read_view(cid)?;
        view.matching_row_ids(tid, role, conds, logic)
    }
}
