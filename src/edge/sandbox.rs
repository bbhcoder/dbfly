use crate::cluster::query::join::JoinKind;
use crate::cluster::query::types::QueryRow;
use crate::storage::FieldValue;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone)]
pub struct SandboxSession {
    pub expires_at: u64,
    pub tables: HashMap<String, Vec<QueryRow>>,
}

#[derive(Clone, Default)]
pub struct EdgeSandbox {
    sessions: Arc<RwLock<HashMap<String, SandboxSession>>>,
}

fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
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

impl EdgeSandbox {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn create_session(&self, ttl_secs: u64, tables: HashMap<String, Vec<QueryRow>>) -> (String, u64) {
        let now = now_secs();
        let expires_at = now.saturating_add(ttl_secs);
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
        let token = format!("sbx_{nanos}");
        let mut map = self.sessions.write().unwrap();
        map.retain(|_, s| s.expires_at > now);
        map.insert(token.clone(), SandboxSession { expires_at, tables });
        (token, expires_at)
    }

    pub fn drop_session(&self, token: &str) -> bool {
        self.sessions.write().unwrap().remove(token).is_some()
    }

    pub fn join_tables(
        &self,
        token: &str,
        left_alias: &str,
        left_on: &str,
        right_alias: &str,
        right_on: &str,
        kind: JoinKind,
    ) -> Result<Vec<Value>, String> {
        let now = now_secs();
        let map = self.sessions.read().unwrap();
        let sess = map.get(token).ok_or_else(|| "invalid sandbox token".to_string())?;
        if sess.expires_at <= now {
            return Err("sandbox token expired".into());
        }
        let left_rows = sess.tables.get(left_alias).ok_or_else(|| format!("missing alias: {left_alias}"))?;
        let right_rows = sess.tables.get(right_alias).ok_or_else(|| format!("missing alias: {right_alias}"))?;

        let mut right_map: HashMap<String, Vec<&QueryRow>> = HashMap::new();
        for r in right_rows {
            if let Some(k) = join_key(r.fields.get(right_on)) {
                right_map.entry(k).or_default().push(r);
            }
        }

        let mut out = Vec::new();
        for l in left_rows {
            let matches = join_key(l.fields.get(left_on)).and_then(|k| right_map.get(&k));
            if let Some(r_list) = matches {
                for r in r_list {
                    out.push(json!({ "left_id": l.row_id, "right_id": r.row_id, "left": l.fields, "right": r.fields }));
                }
            } else if kind == JoinKind::Left {
                out.push(json!({ "left_id": l.row_id, "right_id": Value::Null, "left": l.fields, "right": Value::Null }));
            }
        }
        Ok(out)
    }
}
