use std::collections::HashMap;

use chrono::NaiveDate;
use rusqlite::params;
use tauri::State;

use crate::ai;
use crate::db::{DbConn, Task, WeeklySummary};
use crate::ai::PlannedTask;
use crate::db::PlanHistory;

// ---------------------------------------------------------------------------
// Task operations
// ---------------------------------------------------------------------------

#[tauri::command]
pub fn get_tasks(db: State<'_, DbConn>, date: String) -> Result<Vec<Task>, String> {
    db.get_tasks(&date).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn add_task(
    db: State<'_, DbConn>,
    date: String,
    title: String,
    priority: String,
    detail: Option<String>,
) -> Result<Task, String> {
    db.add_task(&date, &title, &priority, detail.as_deref().unwrap_or(""))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_task(
    db: State<'_, DbConn>,
    id: i64,
    title: Option<String>,
    completed: Option<bool>,
    priority: Option<String>,
    sort_order: Option<i64>,
) -> Result<Task, String> {
    db.update_task(id, title, completed, priority, sort_order)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_task(db: State<'_, DbConn>, id: i64) -> Result<bool, String> {
    db.delete_task(id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn reorder_tasks(db: State<'_, DbConn>, task_ids: Vec<i64>) -> Result<bool, String> {
    db.reorder_tasks(task_ids).map_err(|e| e.to_string())
}

// ---------------------------------------------------------------------------
// Weekly summary
// ---------------------------------------------------------------------------

#[tauri::command]
pub fn get_week_summary(
    db: State<'_, DbConn>,
    year: i32,
    week: i32,
) -> Result<Option<WeeklySummary>, String> {
    db.get_week_summary(year, week).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn generate_ai_summary(
    db: State<'_, DbConn>,
    year: i32,
    week: i32,
) -> Result<WeeklySummary, String> {
    let monday = NaiveDate::from_isoywd_opt(year, week as u32, chrono::Weekday::Mon)
        .ok_or_else(|| format!("无效的 ISO 周: year={}, week={}", year, week))?;

    let mut all_tasks: Vec<Task> = Vec::new();
    for i in 0..7 {
        let date = monday + chrono::Duration::days(i);
        let tasks = db.get_tasks(&date.to_string()).map_err(|e| e.to_string())?;
        all_tasks.extend(tasks);
    }

    ai::generate_summary(&db, all_tasks, year, week).await
}

#[tauri::command]
pub async fn generate_plan(
    db: State<'_, DbConn>,
    goal: String,
    year: i32,
    week: i32,
) -> Result<(Vec<PlannedTask>, String), String> {
    let monday = NaiveDate::from_isoywd_opt(year, week as u32, chrono::Weekday::Mon)
        .ok_or_else(|| format!("无效的 ISO 周: year={}, week={}", year, week))?;

    let mut week_dates: Vec<String> = Vec::new();
    let mut existing_tasks: Vec<Task> = Vec::new();
    for i in 0..7 {
        let date = monday + chrono::Duration::days(i);
        let date_str = date.to_string();
        week_dates.push(date_str.clone());
        let tasks = db.get_tasks(&date_str).map_err(|e| e.to_string())?;
        existing_tasks.extend(tasks);
    }

    // Collect history: past 4 weeks of tasks
    let mut history_tasks: Vec<Task> = Vec::new();
    for w in 1..=4 {
        let hist_week = week - w;
        let (hist_year, hist_week) = if hist_week <= 0 {
            (year - 1, hist_week + 52)
        } else {
            (year, hist_week)
        };
        if let Some(hist_monday) =
            NaiveDate::from_isoywd_opt(hist_year, hist_week as u32, chrono::Weekday::Mon)
        {
            for i in 0..7 {
                let date = hist_monday + chrono::Duration::days(i);
                let tasks = db.get_tasks(&date.to_string()).map_err(|e| e.to_string())?;
                history_tasks.extend(tasks);
            }
        }
    }

    let (tasks, note) = ai::generate_plan(&db, goal.clone(), week_dates, existing_tasks, history_tasks).await?;

    // Save to plan history
    let tasks_json = serde_json::to_string(&tasks).unwrap_or_default();
    let _ = db.save_plan_history(&goal, &tasks_json, &note, year, week);

    Ok((tasks, note))
}

// ---------------------------------------------------------------------------
// Settings
// ---------------------------------------------------------------------------

#[tauri::command]
pub fn get_settings(db: State<'_, DbConn>) -> Result<HashMap<String, String>, String> {
    db.get_settings().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_setting(db: State<'_, DbConn>, key: String, value: String) -> Result<bool, String> {
    db.save_setting(&key, &value).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn test_ai_connection(db: State<'_, DbConn>) -> Result<String, String> {
    ai::test_connection(&db).await
}

// ---------------------------------------------------------------------------
// Data management — export JSON
// ---------------------------------------------------------------------------

#[tauri::command]
pub fn export_json(db: State<'_, DbConn>) -> Result<String, String> {
    let settings = db.get_settings().map_err(|e| e.to_string())?;

    let tasks = {
        let conn = db.0.lock().unwrap();
        let mut stmt = conn
            .prepare(
                "SELECT id, date, title, completed, priority, sort_order, created_at, updated_at, detail
                 FROM tasks ORDER BY date, sort_order",
            )
            .map_err(|e| e.to_string())?;

        let rows = stmt
            .query_map(params![], |row| {
                Ok(Task {
                    id: row.get(0)?,
                    date: row.get(1)?,
                    title: row.get(2)?,
                    completed: row.get::<_, i32>(3)? != 0,
                    priority: row.get(4)?,
                    sort_order: row.get(5)?,
                    created_at: row.get(6)?,
                    updated_at: row.get(7)?,
                    detail: row.get::<_, Option<String>>(8)?.unwrap_or_default(),
                })
            })
            .map_err(|e| e.to_string())?;

        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?
    };

    let export = serde_json::json!({
        "version": "1.0",
        "exported_at": chrono::Utc::now().to_rfc3339(),
        "tasks": tasks,
        "settings": settings,
    });

    serde_json::to_string_pretty(&export).map_err(|e| e.to_string())
}

// ---------------------------------------------------------------------------
// Data management — import JSON
// ---------------------------------------------------------------------------

#[tauri::command]
pub fn import_json(db: State<'_, DbConn>, data: String) -> Result<bool, String> {
    let value: serde_json::Value = serde_json::from_str(&data).map_err(|e| e.to_string())?;

    // Import settings
    if let Some(settings) = value.get("settings").and_then(|s| s.as_object()) {
        for (k, v) in settings {
            if let Some(val) = v.as_str() {
                db.save_setting(k, val).map_err(|e| e.to_string())?;
            }
        }
    }

    // Import tasks
    if let Some(tasks) = value.get("tasks").and_then(|t| t.as_array()) {
        let conn = db.0.lock().unwrap();
        for task in tasks {
            let date = task["date"].as_str().unwrap_or("");
            let title = task["title"].as_str().unwrap_or("");
            let completed = task["completed"].as_bool().unwrap_or(false) as i32;
            let priority = task["priority"].as_str().unwrap_or("medium");
            let sort_order = task["sort_order"].as_i64().unwrap_or(0);

            conn.execute(
                "INSERT INTO tasks (date, title, completed, priority, sort_order)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![date, title, completed, priority, sort_order],
            )
            .map_err(|e| e.to_string())?;
        }
    }

    Ok(true)
}

// ---------------------------------------------------------------------------
// Data management — export CSV
// ---------------------------------------------------------------------------

#[tauri::command]
pub fn export_csv(db: State<'_, DbConn>, year: i32, week: i32) -> Result<String, String> {
    let monday = NaiveDate::from_isoywd_opt(year, week as u32, chrono::Weekday::Mon)
        .ok_or_else(|| format!("无效的 ISO 周: year={}, week={}", year, week))?;

    let mut csv = String::from("日期,任务,优先级,状态\n");

    for i in 0..7 {
        let date = monday + chrono::Duration::days(i);
        let tasks = db.get_tasks(&date.to_string()).map_err(|e| e.to_string())?;
        for task in tasks {
            let status = if task.completed { "已完成" } else { "未完成" };
            csv.push_str(&format!(
                "{},{},{},{}\n",
                date, task.title, task.priority, status
            ));
        }
    }

    Ok(csv)
}

// ---------------------------------------------------------------------------
// Plan history
// ---------------------------------------------------------------------------

#[tauri::command]
pub fn get_plan_history(db: State<'_, DbConn>) -> Result<Vec<PlanHistory>, String> {
    db.get_plan_history(None).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_plan_history(db: State<'_, DbConn>, id: i64) -> Result<bool, String> {
    db.delete_plan_history(id).map_err(|e| e.to_string())
}
