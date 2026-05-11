use std::collections::HashMap;
use std::sync::Mutex;

use rusqlite::{params, Connection, Result};
use serde::{Deserialize, Serialize};

pub struct DbConn(pub Mutex<Connection>);

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Task {
    pub id: i64,
    pub date: String,
    pub title: String,
    pub completed: bool,
    pub priority: String,
    pub sort_order: i64,
    pub created_at: String,
    pub updated_at: String,
    pub detail: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct WeeklySummary {
    pub id: i64,
    pub year: i32,
    pub week_number: i32,
    pub total_tasks: i32,
    pub completed_tasks: i32,
    pub efficiency_score: i32,
    pub ai_analysis: String,
    pub ai_suggestions: String,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PlanHistory {
    pub id: i64,
    pub goal: String,
    pub tasks_json: String,
    pub note: String,
    pub year: i32,
    pub week: i32,
    pub created_at: String,
}

pub fn init_db(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS tasks (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            date TEXT NOT NULL,
            title TEXT NOT NULL,
            completed INTEGER DEFAULT 0,
            priority TEXT DEFAULT 'medium',
            sort_order INTEGER DEFAULT 0,
            created_at TEXT DEFAULT (datetime('now')),
            updated_at TEXT DEFAULT (datetime('now')),
            detail TEXT DEFAULT ''
        );

        CREATE TABLE IF NOT EXISTS weekly_summaries (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            year INTEGER,
            week_number INTEGER,
            total_tasks INTEGER,
            completed_tasks INTEGER,
            efficiency_score INTEGER,
            ai_analysis TEXT,
            ai_suggestions TEXT,
            created_at TEXT DEFAULT (datetime('now'))
        );

        CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );

        INSERT OR IGNORE INTO settings (key, value) VALUES ('ai_provider', 'claude');
        INSERT OR IGNORE INTO settings (key, value) VALUES ('theme', 'light');

        CREATE TABLE IF NOT EXISTS plan_history (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            goal TEXT NOT NULL,
            tasks_json TEXT NOT NULL,
            note TEXT DEFAULT '',
            year INTEGER,
            week INTEGER,
            created_at TEXT DEFAULT (datetime('now'))
        );
        ",
    )?;

    // Migration: add detail column if missing
    let has_detail: bool = conn
        .prepare("SELECT detail FROM tasks LIMIT 1")
        .is_ok();
    if !has_detail {
        conn.execute_batch("ALTER TABLE tasks ADD COLUMN detail TEXT DEFAULT '';")?;
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Task CRUD
// ---------------------------------------------------------------------------

impl DbConn {
    pub fn get_tasks(&self, date: &str) -> Result<Vec<Task>> {
        let conn = self.0.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, date, title, completed, priority, sort_order, created_at, updated_at, detail
             FROM tasks WHERE date = ?1 ORDER BY sort_order",
        )?;
        let tasks = stmt
            .query_map(params![date], |row| {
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
            })?
            .collect::<Result<Vec<_>>>()?;
        Ok(tasks)
    }

    pub fn add_task(&self, date: &str, title: &str, priority: &str, detail: &str) -> Result<Task> {
        let conn = self.0.lock().unwrap();
        let max_order: i64 = conn
            .query_row(
                "SELECT COALESCE(MAX(sort_order), 0) FROM tasks WHERE date = ?1",
                params![date],
                |row| row.get(0),
            )
            .unwrap_or(0);

        let new_order = max_order + 1;
        conn.execute(
            "INSERT INTO tasks (date, title, priority, sort_order, detail) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![date, title, priority, new_order, detail],
        )?;

        let id = conn.last_insert_rowid();
        let task = conn.query_row(
            "SELECT id, date, title, completed, priority, sort_order, created_at, updated_at, detail
             FROM tasks WHERE id = ?1",
            params![id],
            |row| {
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
            },
        )?;
        Ok(task)
    }

    pub fn update_task(
        &self,
        id: i64,
        title: Option<String>,
        completed: Option<bool>,
        priority: Option<String>,
        sort_order: Option<i64>,
    ) -> Result<Task> {
        let conn = self.0.lock().unwrap();

        if let Some(t) = title {
            conn.execute(
                "UPDATE tasks SET title = ?1, updated_at = datetime('now') WHERE id = ?2",
                params![t, id],
            )?;
        }
        if let Some(c) = completed {
            conn.execute(
                "UPDATE tasks SET completed = ?1, updated_at = datetime('now') WHERE id = ?2",
                params![c as i32, id],
            )?;
        }
        if let Some(p) = priority {
            conn.execute(
                "UPDATE tasks SET priority = ?1, updated_at = datetime('now') WHERE id = ?2",
                params![p, id],
            )?;
        }
        if let Some(s) = sort_order {
            conn.execute(
                "UPDATE tasks SET sort_order = ?1, updated_at = datetime('now') WHERE id = ?2",
                params![s, id],
            )?;
        }

        let task = conn.query_row(
            "SELECT id, date, title, completed, priority, sort_order, created_at, updated_at, detail
             FROM tasks WHERE id = ?1",
            params![id],
            |row| {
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
            },
        )?;
        Ok(task)
    }

    pub fn delete_task(&self, id: i64) -> Result<bool> {
        let conn = self.0.lock().unwrap();
        let rows = conn.execute("DELETE FROM tasks WHERE id = ?1", params![id])?;
        Ok(rows > 0)
    }

    pub fn reorder_tasks(&self, task_ids: Vec<i64>) -> Result<bool> {
        let conn = self.0.lock().unwrap();
        for (i, &tid) in task_ids.iter().enumerate() {
            conn.execute(
                "UPDATE tasks SET sort_order = ?1, updated_at = datetime('now') WHERE id = ?2",
                params![i as i64, tid],
            )?;
        }
        Ok(true)
    }

    // -----------------------------------------------------------------------
    // Settings
    // -----------------------------------------------------------------------

    pub fn get_settings(&self) -> Result<HashMap<String, String>> {
        let conn = self.0.lock().unwrap();
        let mut stmt = conn.prepare("SELECT key, value FROM settings")?;
        let settings = stmt
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })?
            .collect::<Result<HashMap<_, _>>>()?;
        Ok(settings)
    }

    pub fn save_setting(&self, key: &str, value: &str) -> Result<bool> {
        let conn = self.0.lock().unwrap();
        conn.execute(
            "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
            params![key, value],
        )?;
        Ok(true)
    }

    // -----------------------------------------------------------------------
    // WeeklySummary
    // -----------------------------------------------------------------------

    pub fn get_week_summary(&self, year: i32, week: i32) -> Result<Option<WeeklySummary>> {
        let conn = self.0.lock().unwrap();
        let result = conn.query_row(
            "SELECT id, year, week_number, total_tasks, completed_tasks,
                    efficiency_score, ai_analysis, ai_suggestions, created_at
             FROM weekly_summaries WHERE year = ?1 AND week_number = ?2",
            params![year, week],
            |row| {
                Ok(WeeklySummary {
                    id: row.get(0)?,
                    year: row.get(1)?,
                    week_number: row.get(2)?,
                    total_tasks: row.get(3)?,
                    completed_tasks: row.get(4)?,
                    efficiency_score: row.get(5)?,
                    ai_analysis: row.get(6)?,
                    ai_suggestions: row.get(7)?,
                    created_at: row.get(8)?,
                })
            },
        );
        match result {
            Ok(summary) => Ok(Some(summary)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e),
        }
    }

    pub fn save_week_summary(
        &self,
        year: i32,
        week: i32,
        total: i32,
        completed: i32,
        score: i32,
        analysis: &str,
        suggestions: &str,
    ) -> Result<WeeklySummary> {
        let conn = self.0.lock().unwrap();
        conn.execute(
            "DELETE FROM weekly_summaries WHERE year = ?1 AND week_number = ?2",
            params![year, week],
        )?;
        conn.execute(
            "INSERT INTO weekly_summaries
             (year, week_number, total_tasks, completed_tasks, efficiency_score, ai_analysis, ai_suggestions)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![year, week, total, completed, score, analysis, suggestions],
        )?;
        let id = conn.last_insert_rowid();
        let summary = conn.query_row(
            "SELECT id, year, week_number, total_tasks, completed_tasks,
                    efficiency_score, ai_analysis, ai_suggestions, created_at
             FROM weekly_summaries WHERE id = ?1",
            params![id],
            |row| {
                Ok(WeeklySummary {
                    id: row.get(0)?,
                    year: row.get(1)?,
                    week_number: row.get(2)?,
                    total_tasks: row.get(3)?,
                    completed_tasks: row.get(4)?,
                    efficiency_score: row.get(5)?,
                    ai_analysis: row.get(6)?,
                    ai_suggestions: row.get(7)?,
                    created_at: row.get(8)?,
                })
            },
        )?;
        Ok(summary)
    }

    // -----------------------------------------------------------------------
    // Plan History
    // -----------------------------------------------------------------------

    pub fn save_plan_history(
        &self,
        goal: &str,
        tasks_json: &str,
        note: &str,
        year: i32,
        week: i32,
    ) -> Result<PlanHistory> {
        let conn = self.0.lock().unwrap();
        conn.execute(
            "INSERT INTO plan_history (goal, tasks_json, note, year, week) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![goal, tasks_json, note, year, week],
        )?;
        let id = conn.last_insert_rowid();
        let record = conn.query_row(
            "SELECT id, goal, tasks_json, note, year, week, created_at FROM plan_history WHERE id = ?1",
            params![id],
            |row| {
                Ok(PlanHistory {
                    id: row.get(0)?,
                    goal: row.get(1)?,
                    tasks_json: row.get(2)?,
                    note: row.get(3)?,
                    year: row.get(4)?,
                    week: row.get(5)?,
                    created_at: row.get(6)?,
                })
            },
        )?;
        Ok(record)
    }

    pub fn get_plan_history(&self, limit: Option<i64>) -> Result<Vec<PlanHistory>> {
        let conn = self.0.lock().unwrap();
        let limit = limit.unwrap_or(50);
        let mut stmt = conn.prepare(
            "SELECT id, goal, tasks_json, note, year, week, created_at
             FROM plan_history ORDER BY created_at DESC LIMIT ?1",
        )?;
        let rows = stmt
            .query_map(params![limit], |row| {
                Ok(PlanHistory {
                    id: row.get(0)?,
                    goal: row.get(1)?,
                    tasks_json: row.get(2)?,
                    note: row.get(3)?,
                    year: row.get(4)?,
                    week: row.get(5)?,
                    created_at: row.get(6)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;
        Ok(rows)
    }

    pub fn delete_plan_history(&self, id: i64) -> Result<bool> {
        let conn = self.0.lock().unwrap();
        let rows = conn.execute("DELETE FROM plan_history WHERE id = ?1", params![id])?;
        Ok(rows > 0)
    }
}
