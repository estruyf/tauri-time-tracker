use crate::tracker::{start_tracking_loop, TrackerState};
use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use sqlx::Row;
use tauri::State;

#[derive(Debug, Serialize, Deserialize)]
pub struct Session {
    pub id: i64,
    pub app_name: String,
    pub bundle_id: Option<String>,
    pub window_title: Option<String>,
    pub start_time: String,
    pub end_time: Option<String>,
    pub duration_seconds: Option<i64>,
    pub project_id: Option<i64>,
    pub customer_id: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DailySummary {
    pub app_name: String,
    pub total_duration_seconds: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Project {
    pub id: i64,
    pub name: String,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Customer {
    pub id: i64,
    pub name: String,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ExcludedApp {
    pub id: i64,
    pub app_name: String,
    pub created_at: String,
}

#[tauri::command]
pub async fn is_tracking(state: State<'_, TrackerState>) -> Result<bool, String> {
    Ok(*state.is_tracking.lock().await)
}

#[tauri::command]
pub async fn start_tracking(
    state: State<'_, TrackerState>,
    poll_seconds: Option<u64>,
) -> Result<(), String> {
    let mut is_tracking = state.is_tracking.lock().await;
    
    if *is_tracking {
        return Err("Already tracking".to_string());
    }
    
    *is_tracking = true;
    drop(is_tracking);
    
    let poll_interval = poll_seconds.unwrap_or(2);
    let state_clone = state.inner().clone();
    
    tokio::spawn(async move {
        start_tracking_loop(state_clone, poll_interval).await;
    });
    
    Ok(())
}

#[tauri::command]
pub async fn stop_tracking(state: State<'_, TrackerState>) -> Result<(), String> {
    let mut is_tracking = state.is_tracking.lock().await;
    
    if !*is_tracking {
        return Err("Not tracking".to_string());
    }
    
    *is_tracking = false;
    
    // Close any open session
    let now = Local::now().to_rfc3339();
    crate::db::close_open_session(&state.db_pool, &now)
        .await
        .map_err(|e| e.to_string())?;
    
    // Clear current session
    let mut current = state.current_session.lock().await;
    *current = None;
    
    Ok(())
}

#[tauri::command]
pub async fn list_sessions_for_date(
    state: State<'_, TrackerState>,
    date: String,
) -> Result<Vec<Session>, String> {
    // date format: YYYY-MM-DD
    let start_time = format!("{}T00:00:00", date);
    let end_time = format!("{}T23:59:59", date);
    
    let rows = sqlx::query(
        r#"
        SELECT id, app_name, bundle_id, window_title, start_time, end_time, 
               duration_seconds, project_id, customer_id
        FROM app_sessions
        WHERE start_time >= ? AND start_time <= ?
        ORDER BY start_time DESC
        "#,
    )
    .bind(&start_time)
    .bind(&end_time)
    .fetch_all(&state.db_pool)
    .await
    .map_err(|e| e.to_string())?;
    
    let sessions: Vec<Session> = rows
        .iter()
        .map(|row| Session {
            id: row.get("id"),
            app_name: row.get("app_name"),
            bundle_id: row.get("bundle_id"),
            window_title: row.get("window_title"),
            start_time: row.get("start_time"),
            end_time: row.get("end_time"),
            duration_seconds: row.get("duration_seconds"),
            project_id: row.get("project_id"),
            customer_id: row.get("customer_id"),
        })
        .collect();
    
    Ok(sessions)
}

#[tauri::command]
pub async fn daily_summary_for_date(
    state: State<'_, TrackerState>,
    date: String,
) -> Result<Vec<DailySummary>, String> {
    let start_time = format!("{}T00:00:00", date);
    let end_time = format!("{}T23:59:59", date);
    
    let rows = sqlx::query(
        r#"
        SELECT app_name, SUM(duration_seconds) as total_duration
        FROM app_sessions
        WHERE start_time >= ? AND start_time <= ? AND duration_seconds IS NOT NULL
        GROUP BY app_name
        ORDER BY total_duration DESC
        "#,
    )
    .bind(&start_time)
    .bind(&end_time)
    .fetch_all(&state.db_pool)
    .await
    .map_err(|e| e.to_string())?;
    
    let summaries: Vec<DailySummary> = rows
        .iter()
        .map(|row| DailySummary {
            app_name: row.get("app_name"),
            total_duration_seconds: row.get("total_duration"),
        })
        .collect();
    
    Ok(summaries)
}

#[tauri::command]
pub async fn list_projects(state: State<'_, TrackerState>) -> Result<Vec<Project>, String> {
    let rows = sqlx::query("SELECT id, name, created_at FROM projects ORDER BY name")
        .fetch_all(&state.db_pool)
        .await
        .map_err(|e| e.to_string())?;
    
    let projects: Vec<Project> = rows
        .iter()
        .map(|row| Project {
            id: row.get("id"),
            name: row.get("name"),
            created_at: row.get("created_at"),
        })
        .collect();
    
    Ok(projects)
}

#[tauri::command]
pub async fn create_project(
    state: State<'_, TrackerState>,
    name: String,
) -> Result<Project, String> {
    let now = Local::now().to_rfc3339();
    
    let result = sqlx::query("INSERT INTO projects (name, created_at) VALUES (?, ?)")
        .bind(&name)
        .bind(&now)
        .execute(&state.db_pool)
        .await
        .map_err(|e| e.to_string())?;
    
    let id = result.last_insert_rowid();
    
    Ok(Project {
        id,
        name,
        created_at: now,
    })
}

#[tauri::command]
pub async fn list_customers(state: State<'_, TrackerState>) -> Result<Vec<Customer>, String> {
    let rows = sqlx::query("SELECT id, name, created_at FROM customers ORDER BY name")
        .fetch_all(&state.db_pool)
        .await
        .map_err(|e| e.to_string())?;
    
    let customers: Vec<Customer> = rows
        .iter()
        .map(|row| Customer {
            id: row.get("id"),
            name: row.get("name"),
            created_at: row.get("created_at"),
        })
        .collect();
    
    Ok(customers)
}

#[tauri::command]
pub async fn create_customer(
    state: State<'_, TrackerState>,
    name: String,
) -> Result<Customer, String> {
    let now = Local::now().to_rfc3339();
    
    let result = sqlx::query("INSERT INTO customers (name, created_at) VALUES (?, ?)")
        .bind(&name)
        .bind(&now)
        .execute(&state.db_pool)
        .await
        .map_err(|e| e.to_string())?;
    
    let id = result.last_insert_rowid();
    
    Ok(Customer {
        id,
        name,
        created_at: now,
    })
}

#[tauri::command]
pub async fn assign_session(
    state: State<'_, TrackerState>,
    session_id: i64,
    project_id: Option<i64>,
    customer_id: Option<i64>,
) -> Result<(), String> {
    sqlx::query("UPDATE app_sessions SET project_id = ?, customer_id = ? WHERE id = ?")
        .bind(project_id)
        .bind(customer_id)
        .bind(session_id)
        .execute(&state.db_pool)
        .await
        .map_err(|e| e.to_string())?;
    
    Ok(())
}

#[tauri::command]
pub async fn add_excluded_app(
    state: State<'_, TrackerState>,
    app_name: String,
) -> Result<ExcludedApp, String> {
    let now = Local::now().to_rfc3339();
    
    let result = sqlx::query("INSERT INTO excluded_apps (app_name, created_at) VALUES (?, ?)")
        .bind(&app_name)
        .bind(&now)
        .execute(&state.db_pool)
        .await
        .map_err(|e| e.to_string())?;
    
    let id = result.last_insert_rowid();
    
    Ok(ExcludedApp {
        id,
        app_name,
        created_at: now,
    })
}

#[tauri::command]
pub async fn list_excluded_apps(state: State<'_, TrackerState>) -> Result<Vec<ExcludedApp>, String> {
    let rows = sqlx::query("SELECT id, app_name, created_at FROM excluded_apps ORDER BY app_name")
        .fetch_all(&state.db_pool)
        .await
        .map_err(|e| e.to_string())?;
    
    let excluded: Vec<ExcludedApp> = rows
        .iter()
        .map(|row| ExcludedApp {
            id: row.get("id"),
            app_name: row.get("app_name"),
            created_at: row.get("created_at"),
        })
        .collect();
    
    Ok(excluded)
}
