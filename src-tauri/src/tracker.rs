use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use std::process::Command;
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::time::{interval, Duration};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AppInfo {
    pub app_name: String,
    pub bundle_id: Option<String>,
    pub window_title: Option<String>,
}

#[derive(Clone)]
pub struct TrackerState {
    pub is_tracking: Arc<Mutex<bool>>,
    pub current_session: Arc<Mutex<Option<AppInfo>>>,
    pub db_pool: SqlitePool,
}

impl TrackerState {
    pub fn new(db_pool: SqlitePool) -> Self {
        Self {
            is_tracking: Arc::new(Mutex::new(false)),
            current_session: Arc::new(Mutex::new(None)),
            db_pool,
        }
    }
}

pub fn get_frontmost_app_info() -> Option<AppInfo> {
    // Get frontmost application name and bundle ID
    let script = r#"
tell application "System Events"
    set frontApp to first application process whose frontmost is true
    set appName to name of frontApp
    set bundleId to bundle identifier of frontApp
    return appName & "|" & bundleId
end tell
    "#;
    
    let output = Command::new("osascript")
        .arg("-e")
        .arg(script)
        .output()
        .ok()?;
    
    if !output.status.success() {
        return None;
    }
    
    let result = String::from_utf8_lossy(&output.stdout);
    let parts: Vec<&str> = result.trim().split('|').collect();
    
    if parts.len() != 2 {
        return None;
    }
    
    let app_name = parts[0].to_string();
    let bundle_id = if parts[1].is_empty() {
        None
    } else {
        Some(parts[1].to_string())
    };
    
    // Get window title (best effort)
    let window_title = get_window_title(&app_name);
    
    Some(AppInfo {
        app_name,
        bundle_id,
        window_title,
    })
}

fn get_window_title(app_name: &str) -> Option<String> {
    let script = format!(
        r#"
tell application "System Events"
    tell process "{}"
        try
            set windowTitle to name of front window
            return windowTitle
        on error
            return ""
        end try
    end tell
end tell
    "#,
        app_name
    );
    
    let output = Command::new("osascript")
        .arg("-e")
        .arg(&script)
        .output()
        .ok()?;
    
    if output.status.success() {
        let title = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if !title.is_empty() {
            return Some(title);
        }
    }
    
    None
}

pub async fn start_tracking_loop(state: TrackerState, poll_seconds: u64) {
    let mut interval = interval(Duration::from_secs(poll_seconds));
    
    loop {
        interval.tick().await;
        
        let is_tracking = *state.is_tracking.lock().await;
        if !is_tracking {
            break;
        }
        
        if let Some(app_info) = get_frontmost_app_info() {
            // Check if app is excluded
            if let Ok(is_excluded) = crate::db::is_app_excluded(&state.db_pool, &app_info.app_name).await {
                if is_excluded {
                    // Close current session if any
                    let mut current = state.current_session.lock().await;
                    if current.is_some() {
                        let now = chrono::Local::now().to_rfc3339();
                        let _ = crate::db::close_open_session(&state.db_pool, &now).await;
                        *current = None;
                    }
                    continue;
                }
            }
            
            let mut current_session = state.current_session.lock().await;
            
            // Check if this is a new app/window
            let is_new_session = match &*current_session {
                None => true,
                Some(current) => {
                    current.app_name != app_info.app_name || 
                    current.window_title != app_info.window_title
                }
            };
            
            if is_new_session {
                let now = chrono::Local::now().to_rfc3339();
                
                // Close previous session if any
                if current_session.is_some() {
                    let _ = crate::db::close_open_session(&state.db_pool, &now).await;
                }
                
                // Start new session
                let _ = sqlx::query(
                    "INSERT INTO app_sessions (app_name, bundle_id, window_title, start_time) VALUES (?, ?, ?, ?)"
                )
                .bind(&app_info.app_name)
                .bind(&app_info.bundle_id)
                .bind(&app_info.window_title)
                .bind(&now)
                .execute(&state.db_pool)
                .await;
                
                *current_session = Some(app_info);
            }
        }
    }
}
