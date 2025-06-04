use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, FromRow)]
pub struct GoLink {
    pub short: String,
    pub url: String,
    pub created_at: DateTime<Utc>,
    pub last_used: Option<DateTime<Utc>>,
    pub usage_count: i64, // SQLite uses i64 for INTEGER
    #[serde(default)]
    pub is_dynamic: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoLinkRequest {
    pub short: String,
    pub url: String,
    #[serde(default)]
    pub is_dynamic: bool,
}
