use crate::storage::{FieldValue, RowId};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum FilterLogic {
    #[default]
    And,
    Or,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FilterOp {
    Eq,
    Ne,
    Gt,
    Gte,
    Lt,
    Lte,
    Contains,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct FilterCond {
    pub col: String,
    pub op: FilterOp,
    pub val: FieldValue,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct QuerySpec {
    #[serde(default, rename = "where")]
    pub where_clauses: Vec<FilterCond>,
    #[serde(default)]
    pub logic: FilterLogic,
    pub cols: Option<Vec<String>>,
    #[serde(alias = "order_by")]
    pub sort_by: Option<String>,
    #[serde(default)]
    pub desc: bool,
    pub limit: Option<usize>,
    #[serde(default)]
    pub offset: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct QueryRow {
    pub row_id: RowId,
    pub fields: HashMap<String, FieldValue>,
}

pub fn cmp_field(a: &FieldValue, b: &FieldValue) -> Ordering {
    match (a, b) {
        (FieldValue::Int(x), FieldValue::Int(y)) => x.cmp(y),
        (FieldValue::Float(x), FieldValue::Float(y)) => x.partial_cmp(y).unwrap_or(Ordering::Equal),
        (FieldValue::Int(x), FieldValue::Float(y)) => (*x as f64).partial_cmp(y).unwrap_or(Ordering::Equal),
        (FieldValue::Float(x), FieldValue::Int(y)) => x.partial_cmp(&(*y as f64)).unwrap_or(Ordering::Equal),
        (FieldValue::Text(x), FieldValue::Text(y)) => x.cmp(y),
        (FieldValue::Bool(x), FieldValue::Bool(y)) => x.cmp(y),
        _ => Ordering::Equal,
    }
}

pub fn matches_cond(val: &FieldValue, op: &FilterOp, target: &FieldValue) -> bool {
    match op {
        FilterOp::Eq => val == target,
        FilterOp::Ne => val != target,
        FilterOp::Gt => cmp_field(val, target) == Ordering::Greater,
        FilterOp::Gte => matches!(cmp_field(val, target), Ordering::Greater | Ordering::Equal),
        FilterOp::Lt => cmp_field(val, target) == Ordering::Less,
        FilterOp::Lte => matches!(cmp_field(val, target), Ordering::Less | Ordering::Equal),
        FilterOp::Contains => match (val, target) {
            (FieldValue::Text(a), FieldValue::Text(b)) => a.contains(b.as_str()),
            _ => false,
        },
    }
}
