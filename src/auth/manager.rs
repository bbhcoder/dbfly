use crate::auth::types::{AuthError, Grant, Permission, Result, Scope, User};
use crate::storage::StorageEngine;
use serde::Serialize;
use std::collections::HashMap;

const USERS_KEY: &str = "users_v1";

#[derive(Debug, Clone, Serialize)]
pub struct UserReport {
    pub username: String,
    pub is_root: bool,
    pub grants: Vec<Grant>,
}

pub struct AuthManager {
    users: HashMap<String, User>,
}

impl AuthManager {
    pub fn load_or_init(engine: &StorageEngine) -> Self {
        let mut users = engine
            .load_auth(USERS_KEY)
            .ok()
            .flatten()
            .and_then(|b| bincode::deserialize::<HashMap<String, User>>(&b).ok())
            .unwrap_or_default();

        if !users.contains_key("root") {
            users.insert(
                "root".into(),
                User { username: "root".into(), token: "root_token".into(), is_root: true, grants: vec![] },
            );
            let mgr = Self { users };
            let _ = mgr.persist(engine);
            return mgr;
        }
        Self { users }
    }

    pub fn persist(&self, engine: &StorageEngine) -> Result<()> {
        let bytes = bincode::serialize(&self.users).map_err(|e| AuthError::InvalidInput(e.to_string()))?;
        engine.save_auth(USERS_KEY, &bytes).map_err(|e| AuthError::InvalidInput(e.to_string()))
    }

    pub fn authenticate(&self, token: &str) -> Result<&User> {
        self.users.values().find(|u| u.token == token).ok_or(AuthError::Unauthorized)
    }

    pub fn authorize(&self, token: &str, cluster: &str, db: Option<&str>, table: Option<&str>, required: Permission) -> Result<String> {
        let user = self.authenticate(token)?;
        if user.is_root {
            return Ok("admin".into());
        }
        let allowed = user.grants.iter().any(|g| g.perm >= required && g.scope.covers(cluster, db, table));
        if allowed { Ok(user.username.clone()) } else { Err(AuthError::Forbidden) }
    }

    pub fn create_user(&mut self, username: &str, token: &str, engine: &StorageEngine) -> Result<()> {
        if self.users.contains_key(username) {
            return Err(AuthError::UserExists(username.into()));
        }
        self.users.insert(username.into(), User { username: username.into(), token: token.into(), is_root: false, grants: vec![] });
        self.persist(engine)
    }

    pub fn delete_user(&mut self, username: &str, engine: &StorageEngine) -> Result<bool> {
        if username == "root" { return Err(AuthError::Forbidden); }
        let removed = self.users.remove(username).is_some();
        if removed { self.persist(engine)?; }
        Ok(removed)
    }

    pub fn grant(&mut self, username: &str, scope: Scope, perm: Permission, engine: &StorageEngine) -> Result<()> {
        let user = self.users.get_mut(username).ok_or_else(|| AuthError::UserNotFound(username.into()))?;
        user.grants.retain(|g| g.scope != scope);
        user.grants.push(Grant { scope, perm });
        self.persist(engine)
    }

    pub fn revoke(&mut self, username: &str, scope: &Scope, engine: &StorageEngine) -> Result<()> {
        let user = self.users.get_mut(username).ok_or_else(|| AuthError::UserNotFound(username.into()))?;
        user.grants.retain(|g| &g.scope != scope);
        self.persist(engine)
    }

    pub fn list_users(&self) -> Vec<String> {
        self.users.keys().cloned().collect()
    }

    pub fn detailed_report(&self) -> Vec<UserReport> {
        let mut out: Vec<UserReport> = self
            .users
            .values()
            .map(|u| UserReport { username: u.username.clone(), is_root: u.is_root, grants: u.grants.clone() })
            .collect();
        out.sort_by(|a, b| a.username.cmp(&b.username));
        out
    }
}
