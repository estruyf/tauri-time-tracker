use sqlx::sqlite::{SqliteConnectOptions, SqlitePool, SqlitePoolOptions};
use sqlx::Row;
use std::path::PathBuf;
use std::str::FromStr;

pub async fn init_db(db_path: PathBuf) -> Result<SqlitePool, sqlx::Error> {
    let db_path_str = db_path.to_str().unwrap();
    
    let options = SqliteConnectOptions::from_str(db_path_str)?
        .create_if_missing(true);
    
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await?;
    
    // Run migrations
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS app_sessions (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            app_name TEXT NOT NULL,
            bundle_id TEXT,
            window_title TEXT,
            start_time TEXT NOT NULL,
            end_time TEXT,
            duration_seconds INTEGER,
            project_id INTEGER,
            customer_id INTEGER,
            FOREIGN KEY (project_id) REFERENCES projects(id),
            FOREIGN KEY (customer_id) REFERENCES customers(id)
        )
        "#,
    )
    .execute(&pool)
    .await?;
    
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS projects (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL UNIQUE,
            created_at TEXT NOT NULL
        )
        "#,
    )
    .execute(&pool)
    .await?;
    
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS customers (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL UNIQUE,
            created_at TEXT NOT NULL
        )
        "#,
    )
    .execute(&pool)
    .await?;
    
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS excluded_apps (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            app_name TEXT NOT NULL UNIQUE,
            created_at TEXT NOT NULL
        )
        "#,
    )
    .execute(&pool)
    .await?;
    
    Ok(pool)
}

pub async fn close_open_session(pool: &SqlitePool, end_time: &str) -> Result<(), sqlx::Error> {
    // Find the open session (one with null end_time)
    let open_session = sqlx::query(
        "SELECT id, start_time FROM app_sessions WHERE end_time IS NULL ORDER BY id DESC LIMIT 1"
    )
    .fetch_optional(pool)
    .await?;
    
    if let Some(session) = open_session {
        let session_id: i64 = session.get("id");
        let start_time_str: String = session.get("start_time");
        
        // Calculate duration
        let start_time = chrono::DateTime::parse_from_rfc3339(&start_time_str)
            .unwrap()
            .with_timezone(&chrono::Local);
        let end_time_dt = chrono::DateTime::parse_from_rfc3339(end_time)
            .unwrap()
            .with_timezone(&chrono::Local);
        let duration = (end_time_dt - start_time).num_seconds();
        
        sqlx::query(
            "UPDATE app_sessions SET end_time = ?, duration_seconds = ? WHERE id = ?"
        )
        .bind(end_time)
        .bind(duration)
        .bind(session_id)
        .execute(pool)
        .await?;
    }
    
    Ok(())
}

pub async fn is_app_excluded(pool: &SqlitePool, app_name: &str) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        "SELECT COUNT(*) as count FROM excluded_apps WHERE app_name = ?"
    )
    .bind(app_name)
    .fetch_one(pool)
    .await?;
    
    let count: i64 = result.get("count");
    Ok(count > 0)
}
