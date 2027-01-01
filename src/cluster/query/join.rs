use crate::cluster::manager::ClusterManager;
use crate::cluster::query::types::{FilterCond, FilterLogic, QueryRow, QuerySpec};
use crate::cluster::read_view::ClusterReadView;
use crate::cluster::types::Result;
use crate::storage::FieldValue;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum JoinKind {
    #[default]
    Inner,
    Left,
}

#[derive(Debug, Clone, Deserialize)]
pub struct JoinSide {
    pub db: String,
    pub tb: String,
    pub on: String,
    #[serde(default, rename = "where")]
    pub where_clauses: Vec<FilterCond>,
    #[serde(default)]
    pub logic: FilterLogic,
}

#[derive(Debug, Clone, Deserialize)]
pub struct JoinSpec {
    pub left: JoinSide,
    pub right: JoinSide,
    #[serde(default)]
    pub kind: JoinKind,
    pub limit: Option<usize>,
}

fn join_key(v: Option<&FieldValue>) -> Option<String> {
    match v? {
        FieldValue::Text(s) => Some(format!("T:{s}")),
        FieldValue::Int(i) => Some(format!("I:{i}")),
        FieldValue::Float(f) => Some(format!("F:{f}")),
        FieldValue::Bool(b) => Some(format!("B:{b}")),
        _ => None,
    }
}

impl ClusterReadView {
    pub fn query_join(&self, role: &str, spec: &JoinSpec) -> Result<Vec<Value>> {
        let l_spec = QuerySpec { where_clauses: spec.left.where_clauses.clone(), logic: spec.left.logic, ..Default::default() };
        let r_spec = QuerySpec { where_clauses: spec.right.where_clauses.clone(), logic: spec.right.logic, ..Default::default() };

        let left_rows = self.query_select(&spec.left.db, &spec.left.tb, role, &l_spec)?;
        let right_rows = self.query_select(&spec.right.db, &spec.right.tb, role, &r_spec)?;

        let mut right_map: HashMap<String, Vec<&QueryRow>> = HashMap::new();
        for r in &right_rows {
            if let Some(k) = join_key(r.fields.get(&spec.right.on)) {
                right_map.entry(k).or_default().push(r);
            }
        }

        let mut out = Vec::new();
        for l in &left_rows {
            let matches = join_key(l.fields.get(&spec.left.on)).and_then(|k| right_map.get(&k));
            if let Some(r_list) = matches {
                for r in r_list {
                    out.push(json!({ "left_id": l.row_id, "right_id": r.row_id, "left": l.fields, "right": r.fields }));
                }
            } else if spec.kind == JoinKind::Left {
                out.push(json!({ "left_id": l.row_id, "right_id": Value::Null, "left": l.fields, "right": Value::Null }));
            }
            if let Some(lim) = spec.limit {
                if out.len() >= lim {
                    out.truncate(lim);
                    break;
                }
            }
        }
        Ok(out)
    }
}

impl ClusterManager {
    pub fn query_join(&mut self, cid: &str, role: &str, spec: &JoinSpec) -> Result<Vec<Value>> {
        let view = self.read_view(cid)?;
        view.query_join(role, spec)
    }
}
