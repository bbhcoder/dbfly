pub mod aggregate;
pub mod filter;
pub mod join;
pub mod types;

use crate::cluster::field_ops::{infer_col_type, table_id_for};
use crate::cluster::manager::ClusterManager;
use crate::cluster::query::types::{cmp_field, FilterCond, FilterLogic, QueryRow, QuerySpec};
use crate::cluster::read_view::ClusterReadView;
use crate::cluster::types::Result;
use crate::storage::FieldValue;
use std::collections::HashMap;

impl ClusterReadView {
    pub fn query_select(&self, db: &str, tb: &str, role: &str, spec: &QuerySpec) -> Result<Vec<QueryRow>> {
        let tid = table_id_for(db, tb);
        let ids = self.matching_row_ids(tid, role, &spec.where_clauses, spec.logic)?;
        let mut rows = Vec::new();
        for rid in ids {
            if let Some(mut fields) = self.get_row(tid, rid, role)? {
                if let Some(ref wanted) = spec.cols {
                    fields.retain(|k, _| wanted.contains(k));
                }
                rows.push(QueryRow { row_id: rid, fields });
            }
        }
        if let Some(ref sort_col) = spec.sort_by {
            rows.sort_by(|a, b| {
                let va = a.fields.get(sort_col).unwrap_or(&FieldValue::Null);
                let vb = b.fields.get(sort_col).unwrap_or(&FieldValue::Null);
                let ord = cmp_field(va, vb);
                if spec.desc { ord.reverse() } else { ord }
            });
        }
        let sliced = rows.into_iter().skip(spec.offset);
        Ok(match spec.limit {
            Some(lim) => sliced.take(lim).collect(),
            None => sliced.collect(),
        })
    }
}

impl ClusterManager {
    pub fn query_select(&mut self, cid: &str, db: &str, tb: &str, role: &str, spec: &QuerySpec) -> Result<Vec<QueryRow>> {
        let view = self.read_view(cid)?;
        view.query_select(db, tb, role, spec)
    }

    pub fn query_update(&mut self, cid: &str, db: &str, tb: &str, role: &str, conds: &[FilterCond], updates: &HashMap<String, FieldValue>) -> Result<usize> {
        self.query_update_logic(cid, db, tb, role, conds, FilterLogic::And, updates)
    }

    pub fn query_update_logic(&mut self, cid: &str, db: &str, tb: &str, role: &str, conds: &[FilterCond], logic: FilterLogic, updates: &HashMap<String, FieldValue>) -> Result<usize> {
        let tid = table_id_for(db, tb);
        let ids = self.matching_row_ids(cid, db, tb, role, conds, logic)?;
        for (k, v) in updates {
            self.ensure_field_ready(cid, db, tb, k, role, infer_col_type(v))?;
        }
        let mut count = 0;
        for rid in ids {
            if let Some(mut fields) = self.get_row(cid, tid, rid, role)? {
                for (k, v) in updates {
                    fields.insert(k.clone(), v.clone());
                }
                self.put_row(cid, tid, rid, role, &fields)?;
                count += 1;
            }
        }
        Ok(count)
    }

    pub fn query_delete(&mut self, cid: &str, db: &str, tb: &str, role: &str, conds: &[FilterCond]) -> Result<usize> {
        self.query_delete_logic(cid, db, tb, role, conds, FilterLogic::And)
    }

    pub fn query_delete_logic(&mut self, cid: &str, db: &str, tb: &str, role: &str, conds: &[FilterCond], logic: FilterLogic) -> Result<usize> {
        let tid = table_id_for(db, tb);
        let ids = self.matching_row_ids(cid, db, tb, role, conds, logic)?;
        let mut count = 0;
        for rid in ids {
            if self.delete_row(cid, tid, rid)? {
                count += 1;
            }
        }
        Ok(count)
    }
}
