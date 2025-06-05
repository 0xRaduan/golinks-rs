pub mod auth;
pub mod db;
pub mod handlers;
pub mod middleware;
pub mod models;

pub use models::{GoLink, GoLinkRequest};

use chrono::Utc;
use sqlx::{Pool, Sqlite};

#[derive(Clone)]
pub struct AppState {
    pub pool: Pool<Sqlite>,
}

impl AppState {
    pub fn new(pool: Pool<Sqlite>) -> Self {
        AppState { pool }
    }

    pub async fn create_link(&self, request: GoLinkRequest) -> Result<GoLink, sqlx::Error> {
        let now = Utc::now();

        sqlx::query(
            r#"
            INSERT INTO golinks (short, url, is_dynamic, created_at, usage_count)
            VALUES (?1, ?2, ?3, ?4, 0)
            "#,
        )
        .bind(&request.short)
        .bind(&request.url)
        .bind(request.is_dynamic)
        .bind(now)
        .execute(&self.pool)
        .await?;

        let link = GoLink {
            short: request.short,
            url: request.url,
            is_dynamic: request.is_dynamic,
            created_at: now,
            last_used: None,
            usage_count: 0,
        };

        Ok(link)
    }

    pub async fn get_link(&self, short: &str) -> Result<Option<GoLink>, sqlx::Error> {
        let link = sqlx::query_as::<_, GoLink>(
            r#"
            SELECT short, url, is_dynamic, created_at, last_used, usage_count
            FROM golinks
            WHERE short = ?1
            "#,
        )
        .bind(short)
        .fetch_optional(&self.pool)
        .await?;

        Ok(link)
    }

    pub async fn use_link(&self, short: &str) -> Result<Option<String>, sqlx::Error> {
        let now = Utc::now();

        // SQLite doesn't support RETURNING in UPDATE before version 3.35
        // So we'll do it in two steps
        let result = sqlx::query(
            r#"
            UPDATE golinks 
            SET last_used = ?1, usage_count = usage_count + 1
            WHERE short = ?2 AND is_dynamic = 0
            "#,
        )
        .bind(now)
        .bind(short)
        .execute(&self.pool)
        .await?;

        if result.rows_affected() > 0 {
            let url_result =
                sqlx::query_scalar::<_, String>("SELECT url FROM golinks WHERE short = ?1")
                    .bind(short)
                    .fetch_optional(&self.pool)
                    .await?;
            Ok(url_result)
        } else {
            Ok(None)
        }
    }

    pub async fn use_dynamic_link(&self, path: &str) -> Result<Option<String>, sqlx::Error> {
        let parts: Vec<&str> = path.split('/').collect();
        if parts.is_empty() {
            return Ok(None);
        }

        let short = parts[0];
        let now = Utc::now();

        // Update usage and get URL
        let result = sqlx::query(
            r#"
            UPDATE golinks 
            SET last_used = ?1, usage_count = usage_count + 1
            WHERE short = ?2 AND is_dynamic = 1
            "#,
        )
        .bind(now)
        .bind(short)
        .execute(&self.pool)
        .await?;

        if result.rows_affected() > 0 {
            let url = sqlx::query_scalar::<_, String>("SELECT url FROM golinks WHERE short = ?1")
                .bind(short)
                .fetch_one(&self.pool)
                .await?;

            let final_url = if parts.len() > 1 {
                let captured = parts[1..].join("/");

                // Check if URL contains {*} placeholder
                if url.contains("{*}") {
                    url.replace("{*}", &captured)
                } else {
                    // Backward compatibility: append to end
                    let mut url = url;
                    if !url.ends_with('/') {
                        url.push('/');
                    }
                    url.push_str(&captured);
                    url
                }
            } else {
                // No captured part, just return the URL
                // If it contains {*}, replace with empty string
                if url.contains("{*}") {
                    url.replace("{*}", "")
                } else {
                    url
                }
            };

            Ok(Some(final_url))
        } else {
            Ok(None)
        }
    }

    pub async fn update_link(
        &self,
        short: &str,
        request: GoLinkRequest,
    ) -> Result<Option<GoLink>, sqlx::Error> {
        // If renaming, need to handle as delete + insert due to PRIMARY KEY
        if short != request.short {
            // Start a transaction
            let mut tx = self.pool.begin().await?;

            // Get the existing link
            let existing = sqlx::query_as::<_, GoLink>(
                "SELECT short, url, is_dynamic, created_at, last_used, usage_count FROM golinks WHERE short = ?1"
            )
            .bind(short)
            .fetch_optional(&mut *tx)
            .await?;

            if let Some(old_link) = existing {
                // Delete old entry
                sqlx::query("DELETE FROM golinks WHERE short = ?1")
                    .bind(short)
                    .execute(&mut *tx)
                    .await?;

                // Insert with new short name
                sqlx::query(
                    r#"
                    INSERT INTO golinks (short, url, is_dynamic, created_at, last_used, usage_count)
                    VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                    "#,
                )
                .bind(&request.short)
                .bind(&request.url)
                .bind(request.is_dynamic)
                .bind(old_link.created_at)
                .bind(old_link.last_used)
                .bind(old_link.usage_count)
                .execute(&mut *tx)
                .await?;

                let link = GoLink {
                    short: request.short,
                    url: request.url,
                    is_dynamic: request.is_dynamic,
                    created_at: old_link.created_at,
                    last_used: old_link.last_used,
                    usage_count: old_link.usage_count,
                };

                tx.commit().await?;
                Ok(Some(link))
            } else {
                Ok(None)
            }
        } else {
            // Simple update
            sqlx::query(
                r#"
                UPDATE golinks
                SET url = ?1, is_dynamic = ?2
                WHERE short = ?3
                "#,
            )
            .bind(&request.url)
            .bind(request.is_dynamic)
            .bind(short)
            .execute(&self.pool)
            .await?;

            let link = self.get_link(short).await?;

            Ok(link)
        }
    }

    pub async fn delete_link(&self, short: &str) -> Result<bool, sqlx::Error> {
        let result = sqlx::query("DELETE FROM golinks WHERE short = ?1")
            .bind(short)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn list_links(&self) -> Result<Vec<GoLink>, sqlx::Error> {
        let links = sqlx::query_as::<_, GoLink>(
            r#"
            SELECT short, url, is_dynamic, created_at, last_used, usage_count
            FROM golinks
            ORDER BY usage_count DESC, created_at DESC
            "#,
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(links)
    }
}
