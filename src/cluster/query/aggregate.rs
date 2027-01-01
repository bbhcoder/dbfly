use crate::cluster::field_ops::table_id_for;
use crate::cluster::manager::ClusterManager;
use crate::cluster::query::types::{FilterCond, FilterLogic};
use crate::cluster::read_view::ClusterReadView;
use crate::cluster::types::Result;
use crate::storage::{FieldValue, RowId};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AggOp {
    Count,
    Sum,
    Avg,
    Min,
    Max,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AggregateSpec {
    #[serde(default, rename = "where")]
    pub where_clauses: Vec<FilterCond>,
    #[serde(default)]
    pub logic: FilterLogic,
    pub op: AggOp,
    pub col: Option<String>,
    pub group_by: Option<String>,
}

fn to_f64(v: &FieldValue) -> Option<f64> {
    match v {
        FieldValue::Int(i) => Some(*i as f64),
        FieldValue::Float(f) => Some(*f),
        _ => None,
    }
}

fn key_str(v: &FieldValue) -> String {
    match v {
        FieldValue::Text(s) => s.clone(),
        FieldValue::Int(i) => i.to_string(),
        FieldValue::Float(f) => f.to_string(),
        FieldValue::Bool(b) => b.to_string(),
        _ => "null".into(),
    }
}

fn compute_agg(op: AggOp, vals: &[FieldValue]) -> Value {
    match op {
        AggOp::Count => json!(vals.len()),
        AggOp::Sum => json!(vals.iter().filter_map(to_f64).sum::<f64>()),
        AggOp::Avg => {
            let nums: Vec<f64> = vals.iter().filter_map(to_f64).collect();
            if nums.is_empty() { json!(0.0) } else { json!(nums.iter().sum::<f64>() / nums.len() as f64) }
        }
        AggOp::Min => vals.iter().filter_map(to_f64).reduce(f64::min).map(|v| json!(v)).unwrap_or(Value::Null),
        AggOp::Max => vals.iter().filter_map(to_f64).reduce(f64::max).map(|v| json!(v)).unwrap_or(Value::Null),
    }
}

impl ClusterReadView {
    pub fn query_aggregate(&self, db: &str, tb: &str, role: &str, spec: &AggregateSpec) -> Result<Value> {
        let tid = table_id_for(db, tb);
        let allowed = self.filter_row_ids(tid, role, &spec.where_clauses, spec.logic)?;
        let gmap: HashMap<RowId, String> = match spec.group_by {
            Some(ref gcol) => self.scan_column(tid, gcol, role)?
                .into_iter()
                .filter(|(rid, _)| allowed.as_ref().map_or(true, |s| s.contains(rid)))
                .map(|(rid, v)| (rid, key_str(&v)))
                .collect(),
            None => HashMap::new(),
        };

        let mut groups: HashMap<String, Vec<FieldValue>> = HashMap::new();
        if let Some(ref c) = spec.col {
            for (rid, val) in self.scan_column(tid, c, role)? {
                if allowed.as_ref().map_or(true, |s| s.contains(&rid)) {
                    let gkey = if spec.group_by.is_some() {
                        gmap.get(&rid).cloned().unwrap_or_else(|| "null".into())
                    } else {
                        "_all".into()
                    };
                    groups.entry(gkey).or_default().push(val);
                }
            }
        } else if spec.group_by.is_some() {
            for (_, gkey) in gmap {
                groups.entry(gkey).or_default().push(FieldValue::Int(1));
            }
        } else if let Some(set) = allowed {
            groups.insert("_all".into(), vec![FieldValue::Int(1); set.len()]);
        }

        if spec.group_by.is_some() {
            let mut out = serde_json::Map::new();
            for (k, vals) in groups {
                out.insert(k, compute_agg(spec.op, &vals));
            }
            Ok(Value::Object(out))
        } else {
            let vals = groups.remove("_all").unwrap_or_default();
            Ok(json!({ "value": compute_agg(spec.op, &vals) }))
        }
    }
}

impl ClusterManager {
    pub fn query_aggregate(&mut self, cid: &str, db: &str, tb: &str, role: &str, spec: &AggregateSpec) -> Result<Value> {
        let view = self.read_view(cid)?;
        view.query_aggregate(db, tb, role, spec)
    }
}
