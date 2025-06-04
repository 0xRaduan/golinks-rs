use sqlx::sqlite::SqlitePoolOptions;
use sqlx::{Pool, Sqlite};

pub async fn init_db(database_url: &str) -> Result<Pool<Sqlite>, sqlx::Error> {
    // Create connection pool with optimized settings
    let pool = SqlitePoolOptions::new()
        .max_connections(25)
        .connect_with(
            database_url
                .parse::<sqlx::sqlite::SqliteConnectOptions>()?
                .create_if_missing(true),
        )
        .await?;

    // Enable WAL mode for better concurrent performance
    sqlx::query("PRAGMA journal_mode = WAL")
        .execute(&pool)
        .await?;

    // Create tables if they don't exist
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS golinks (
            short TEXT PRIMARY KEY NOT NULL,
            url TEXT NOT NULL,
            is_dynamic BOOLEAN NOT NULL DEFAULT 0,
            created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
            last_used DATETIME,
            usage_count INTEGER NOT NULL DEFAULT 0
        )
        "#,
    )
    .execute(&pool)
    .await?;

    // Create index for faster lookups
    sqlx::query("CREATE INDEX IF NOT EXISTS idx_golinks_usage ON golinks(usage_count DESC)")
        .execute(&pool)
        .await?;

    Ok(pool)
}
