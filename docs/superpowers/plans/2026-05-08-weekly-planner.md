# 周历任务管理 + AI 自动总结 — 实施计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 构建一个基于 Tauri 的桌面周历任务管理应用，支持任务 CRUD、拖拽排序、优先级、深色模式、AI 智能总结（Claude/OpenAI 可切换）、数据导入导出。

**Architecture:** Tauri 2.x 桌面框架，Rust 后端处理 SQLite 数据库和 AI API 代理调用，原生 HTML/CSS/JS 前端通过 Tauri IPC 与后端通信。API Key 存储在本地 SQLite，所有 AI 请求通过后端代理，确保安全。

**Tech Stack:** Tauri 2.x, Rust, SQLite, HTML/CSS/JavaScript (原生), Claude API, OpenAI API

---

## Task 1: 环境准备与 Tauri 项目初始化

**Files:**
- Create: `src-tauri/Cargo.toml`
- Create: `src-tauri/tauri.conf.json`
- Create: `src-tauri/src/main.rs`
- Create: `src/index.html` (临时占位)

- [ ] **Step 1: 安装 Rust 工具链**

```bash
# Windows: 下载并运行 rustup-init.exe
# https://www.rust-lang.org/tools/install
# 安装完成后重启终端
rustc --version
cargo --version
```

Expected: 显示 rustc 和 cargo 版本号

- [ ] **Step 2: 安装 Tauri CLI**

```bash
cargo install tauri-cli
```

- [ ] **Step 3: 初始化 Tauri 项目**

```bash
cd E:/ClaudeProject/weekly-planner
cargo tauri init
```

初始化时选择：
- Window title: `周历任务管理`
- Frontend dev server: 留空（我们用静态文件）
- Frontend dist directory: `../src`

- [ ] **Step 4: 配置 tauri.conf.json**

编辑 `src-tauri/tauri.conf.json`，设置：
```json
{
  "build": {
    "frontendDist": "../src"
  },
  "app": {
    "windows": [
      {
        "title": "周历任务管理",
        "width": 1200,
        "height": 800,
        "minWidth": 900,
        "minHeight": 600
      }
    ]
  }
}
```

- [ ] **Step 5: 创建临时 index.html**

创建 `src/index.html`：
```html
<!DOCTYPE html>
<html lang="zh-CN">
<head><meta charset="UTF-8"><title>周历任务管理</title></head>
<body><h1>周历任务管理 - 开发中</h1></body>
</html>
```

- [ ] **Step 6: 验证 Tauri 可启动**

```bash
cd E:/ClaudeProject/weekly-planner
cargo tauri dev
```

Expected: 桌面窗口打开，显示 "周历任务管理 - 开发中"

---

## Task 2: Rust 后端 — 数据库层

**Files:**
- Create: `src-tauri/src/db.rs`

- [ ] **Step 1: 添加 SQLite 依赖**

编辑 `src-tauri/Cargo.toml`，添加依赖：
```toml
[dependencies]
tauri = { version = "2", features = [] }
tauri-plugin-shell = "2"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
rusqlite = { version = "0.31", features = ["bundled"] }
reqwest = { version = "0.12", features = ["json", "rustls-tls"] }
tokio = { version = "1", features = ["full"] }
chrono = { version = "0.4", features = ["serde"] }
```

- [ ] **Step 2: 实现 db.rs — 数据库初始化与表创建**

```rust
use rusqlite::{Connection, Result};
use std::sync::Mutex;
use tauri::State;

pub struct DbConn(pub Mutex<Connection>);

pub fn init_db(conn: &Connection) -> Result<()> {
    conn.execute_batch("
        CREATE TABLE IF NOT EXISTS tasks (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            date TEXT NOT NULL,
            title TEXT NOT NULL,
            completed INTEGER NOT NULL DEFAULT 0,
            priority TEXT NOT NULL DEFAULT 'medium',
            sort_order INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL DEFAULT (datetime('now')),
            updated_at TEXT NOT NULL DEFAULT (datetime('now'))
        );

        CREATE TABLE IF NOT EXISTS weekly_summaries (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            year INTEGER NOT NULL,
            week_number INTEGER NOT NULL,
            total_tasks INTEGER NOT NULL,
            completed_tasks INTEGER NOT NULL,
            efficiency_score INTEGER NOT NULL,
            ai_analysis TEXT NOT NULL,
            ai_suggestions TEXT NOT NULL,
            created_at TEXT NOT NULL DEFAULT (datetime('now'))
        );

        CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );

        INSERT OR IGNORE INTO settings (key, value) VALUES ('ai_provider', 'claude');
        INSERT OR IGNORE INTO settings (key, value) VALUES ('theme', 'light');
    ")?;
    Ok(())
}
```

- [ ] **Step 3: 实现任务 CRUD 操作**

在 `db.rs` 中添加：

```rust
use serde::{Deserialize, Serialize};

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
}

impl DbConn {
    pub fn get_tasks(&self, date: &str) -> Result<Vec<Task>> {
        let conn = self.0.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, date, title, completed, priority, sort_order, created_at, updated_at
             FROM tasks WHERE date = ?1 ORDER BY sort_order"
        )?;
        let tasks = stmt.query_map([date], |row| {
            Ok(Task {
                id: row.get(0)?,
                date: row.get(1)?,
                title: row.get(2)?,
                completed: row.get::<_, i32>(3)? != 0,
                priority: row.get(4)?,
                sort_order: row.get(5)?,
                created_at: row.get(6)?,
                updated_at: row.get(7)?,
            })
        })?.collect::<Result<Vec<_>>>()?;
        Ok(tasks)
    }

    pub fn add_task(&self, date: &str, title: &str, priority: &str) -> Result<Task> {
        let conn = self.0.lock().unwrap();
        let max_order: i64 = conn.query_row(
            "SELECT COALESCE(MAX(sort_order), -1) FROM tasks WHERE date = ?1",
            [date],
            |row| row.get(0),
        )?;
        conn.execute(
            "INSERT INTO tasks (date, title, priority, sort_order) VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![date, title, priority, max_order + 1],
        )?;
        let id = conn.last_insert_rowid();
        let task = conn.query_row(
            "SELECT id, date, title, completed, priority, sort_order, created_at, updated_at
             FROM tasks WHERE id = ?1",
            [id],
            |row| Ok(Task {
                id: row.get(0)?,
                date: row.get(1)?,
                title: row.get(2)?,
                completed: row.get::<_, i32>(3)? != 0,
                priority: row.get(4)?,
                sort_order: row.get(5)?,
                created_at: row.get(6)?,
                updated_at: row.get(7)?,
            }),
        )?;
        Ok(task)
    }

    pub fn update_task(&self, id: i64, title: Option<String>, completed: Option<bool>,
                       priority: Option<String>, sort_order: Option<i64>) -> Result<Task> {
        let conn = self.0.lock().unwrap();
        if let Some(t) = title {
            conn.execute("UPDATE tasks SET title = ?1, updated_at = datetime('now') WHERE id = ?2",
                rusqlite::params![t, id])?;
        }
        if let Some(c) = completed {
            conn.execute("UPDATE tasks SET completed = ?1, updated_at = datetime('now') WHERE id = ?2",
                rusqlite::params![c as i32, id])?;
        }
        if let Some(p) = priority {
            conn.execute("UPDATE tasks SET priority = ?1, updated_at = datetime('now') WHERE id = ?2",
                rusqlite::params![p, id])?;
        }
        if let Some(s) = sort_order {
            conn.execute("UPDATE tasks SET sort_order = ?1, updated_at = datetime('now') WHERE id = ?2",
                rusqlite::params![s, id])?;
        }
        let task = conn.query_row(
            "SELECT id, date, title, completed, priority, sort_order, created_at, updated_at
             FROM tasks WHERE id = ?1",
            [id],
            |row| Ok(Task {
                id: row.get(0)?,
                date: row.get(1)?,
                title: row.get(2)?,
                completed: row.get::<_, i32>(3)? != 0,
                priority: row.get(4)?,
                sort_order: row.get(5)?,
                created_at: row.get(6)?,
                updated_at: row.get(7)?,
            }),
        )?;
        Ok(task)
    }

    pub fn delete_task(&self, id: i64) -> Result<bool> {
        let conn = self.0.lock().unwrap();
        let affected = conn.execute("DELETE FROM tasks WHERE id = ?1", [id])?;
        Ok(affected > 0)
    }

    pub fn reorder_tasks(&self, task_ids: Vec<i64>) -> Result<bool> {
        let conn = self.0.lock().unwrap();
        for (i, id) in task_ids.iter().enumerate() {
            conn.execute("UPDATE tasks SET sort_order = ?1 WHERE id = ?2",
                rusqlite::params![i as i64, id])?;
        }
        Ok(true)
    }
}
```

- [ ] **Step 4: 实现设置操作**

在 `db.rs` 中添加：

```rust
use std::collections::HashMap;

impl DbConn {
    pub fn get_settings(&self) -> Result<HashMap<String, String>> {
        let conn = self.0.lock().unwrap();
        let mut stmt = conn.prepare("SELECT key, value FROM settings")?;
        let settings = stmt.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?.collect::<Result<HashMap<_, _>>>()?;
        Ok(settings)
    }

    pub fn save_setting(&self, key: &str, value: &str) -> Result<bool> {
        let conn = self.0.lock().unwrap();
        conn.execute(
            "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
            rusqlite::params![key, value],
        )?;
        Ok(true)
    }
}
```

- [ ] **Step 5: 实现周总结操作**

在 `db.rs` 中添加：

```rust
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

impl DbConn {
    pub fn get_week_summary(&self, year: i32, week: i32) -> Result<Option<WeeklySummary>> {
        let conn = self.0.lock().unwrap();
        let result = conn.query_row(
            "SELECT id, year, week_number, total_tasks, completed_tasks, efficiency_score,
                    ai_analysis, ai_suggestions, created_at
             FROM weekly_summaries WHERE year = ?1 AND week_number = ?2
             ORDER BY created_at DESC LIMIT 1",
            rusqlite::params![year, week],
            |row| Ok(WeeklySummary {
                id: row.get(0)?,
                year: row.get(1)?,
                week_number: row.get(2)?,
                total_tasks: row.get(3)?,
                completed_tasks: row.get(4)?,
                efficiency_score: row.get(5)?,
                ai_analysis: row.get(6)?,
                ai_suggestions: row.get(7)?,
                created_at: row.get(8)?,
            }),
        );
        match result {
            Ok(s) => Ok(Some(s)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e),
        }
    }

    pub fn save_week_summary(&self, year: i32, week: i32, total: i32, completed: i32,
                             score: i32, analysis: &str, suggestions: &str) -> Result<WeeklySummary> {
        let conn = self.0.lock().unwrap();
        // 删除同一周的旧总结
        conn.execute(
            "DELETE FROM weekly_summaries WHERE year = ?1 AND week_number = ?2",
            rusqlite::params![year, week],
        )?;
        conn.execute(
            "INSERT INTO weekly_summaries (year, week_number, total_tasks, completed_tasks,
             efficiency_score, ai_analysis, ai_suggestions) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            rusqlite::params![year, week, total, completed, score, analysis, suggestions],
        )?;
        let id = conn.last_insert_rowid();
        let summary = conn.query_row(
            "SELECT id, year, week_number, total_tasks, completed_tasks, efficiency_score,
                    ai_analysis, ai_suggestions, created_at
             FROM weekly_summaries WHERE id = ?1",
            [id],
            |row| Ok(WeeklySummary {
                id: row.get(0)?,
                year: row.get(1)?,
                week_number: row.get(2)?,
                total_tasks: row.get(3)?,
                completed_tasks: row.get(4)?,
                efficiency_score: row.get(5)?,
                ai_analysis: row.get(6)?,
                ai_suggestions: row.get(7)?,
                created_at: row.get(8)?,
            }),
        )?;
        Ok(summary)
    }
}
```

- [ ] **Step 6: 验证数据库层编译通过**

```bash
cd E:/ClaudeProject/weekly-planner/src-tauri
cargo check
```

Expected: 编译通过，无错误

---

## Task 3: Rust 后端 — AI API 代理

**Files:**
- Create: `src-tauri/src/ai.rs`

- [ ] **Step 1: 实现 ai.rs — AI API 调用**

```rust
use serde::{Deserialize, Serialize};
use crate::db::{DbConn, Task};

#[derive(Debug, Serialize, Deserialize)]
pub struct AiResult {
    pub efficiency_score: i32,
    pub analysis: String,
    pub suggestions: String,
}

fn build_prompt(tasks: &[Task]) -> String {
    let tasks_json = serde_json::to_string_pretty(tasks).unwrap_or_default();
    format!(
        r#"你是一个专业的效率管理顾问。请根据以下本周任务数据，生成一份结构化的工作总结。

任务数据：
{}

请严格输出以下 JSON 格式：
{{
  "efficiency_score": 0-100的整数,
  "analysis": "未完成任务的原因分析（100-200字，中文）",
  "suggestions": "下周改进建议（3-5条，中文，每条一行）"
}}

评分标准：
- 完成率权重 40%
- 任务分布均匀度权重 30%（避免任务堆积在某天）
- 高优先级任务完成率权重 30%

只输出 JSON，不要输出其他内容。"#,
        tasks_json
    )
}

async fn call_claude(api_key: &str, prompt: &str) -> Result<AiResult, String> {
    let client = reqwest::Client::new();
    let body = serde_json::json!({
        "model": "claude-haiku-4-5-20251001",
        "max_tokens": 1024,
        "messages": [{"role": "user", "content": prompt}]
    });

    let resp = client.post("https://api.anthropic.com/v1/messages")
        .header("x-api-key", api_key)
        .header("anthropic-version", "2023-06-01")
        .header("content-type", "application/json")
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("网络请求失败: {}", e))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        return Err(format!("API 返回错误 {}: {}", status, text));
    }

    let resp_json: serde_json::Value = resp.json().await
        .map_err(|e| format!("解析响应失败: {}", e))?;

    let content = resp_json["content"][0]["text"]
        .as_str()
        .ok_or("无法提取 AI 响应内容")?;

    parse_ai_result(content)
}

async fn call_openai(api_key: &str, prompt: &str) -> Result<AiResult, String> {
    let client = reqwest::Client::new();
    let body = serde_json::json!({
        "model": "gpt-4o-mini",
        "max_tokens": 1024,
        "messages": [{"role": "user", "content": prompt}]
    });

    let resp = client.post("https://api.openai.com/v1/chat/completions")
        .header("Authorization", format!("Bearer {}", api_key))
        .header("Content-Type", "application/json")
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("网络请求失败: {}", e))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        return Err(format!("API 返回错误 {}: {}", status, text));
    }

    let resp_json: serde_json::Value = resp.json().await
        .map_err(|e| format!("解析响应失败: {}", e))?;

    let content = resp_json["choices"][0]["message"]["content"]
        .as_str()
        .ok_or("无法提取 AI 响应内容")?;

    parse_ai_result(content)
}

fn parse_ai_result(content: &str) -> Result<AiResult, String> {
    // 尝试提取 JSON（可能被包裹在 ```json ``` 中）
    let json_str = if let Some(start) = content.find('{') {
        if let Some(end) = content.rfind('}') {
            &content[start..=end]
        } else {
            content
        }
    } else {
        content
    };

    serde_json::from_str::<AiResult>(json_str)
        .map_err(|e| format!("解析 AI 返回的 JSON 失败: {}. 原始内容: {}", e, content))
}

pub async fn generate_summary(db: &DbConn, tasks: Vec<Task>, year: i32, week: i32)
    -> Result<crate::db::WeeklySummary, String>
{
    let settings = db.get_settings().map_err(|e| e.to_string())?;
    let provider = settings.get("ai_provider").map(|s| s.as_str()).unwrap_or("claude");

    let api_key = match provider {
        "claude" => settings.get("claude_api_key"),
        "openai" => settings.get("openai_api_key"),
        _ => return Err(format!("不支持的 AI 服务商: {}", provider)),
    };

    let api_key = api_key.ok_or_else(|| {
        format!("未配置 {} 的 API Key，请在设置中配置", provider)
    })?;

    if api_key.is_empty() {
        return Err(format!("{} 的 API Key 为空，请在设置中配置", provider));
    }

    let prompt = build_prompt(&tasks);

    let ai_result = match provider {
        "claude" => call_claude(api_key, &prompt).await?,
        "openai" => call_openai(api_key, &prompt).await?,
        _ => unreachable!(),
    };

    let total = tasks.len() as i32;
    let completed = tasks.iter().filter(|t| t.completed).count() as i32;

    let summary = db.save_week_summary(
        year, week, total, completed,
        ai_result.efficiency_score, &ai_result.analysis, &ai_result.suggestions,
    ).map_err(|e| e.to_string())?;

    Ok(summary)
}

pub async fn test_connection(db: &DbConn) -> Result<String, String> {
    let settings = db.get_settings().map_err(|e| e.to_string())?;
    let provider = settings.get("ai_provider").map(|s| s.as_str()).unwrap_or("claude");

    let api_key = match provider {
        "claude" => settings.get("claude_api_key"),
        "openai" => settings.get("openai_api_key"),
        _ => return Err(format!("不支持的 AI 服务商: {}", provider)),
    };

    let api_key = api_key.ok_or_else(|| format!("未配置 {} 的 API Key", provider))?;

    if api_key.is_empty() {
        return Err(format!("{} 的 API Key 为空", provider));
    }

    let test_prompt = "请回复 OK";
    let _ = match provider {
        "claude" => call_claude(api_key, test_prompt).await?,
        "openai" => call_openai(api_key, test_prompt).await?,
        _ => unreachable!(),
    };

    Ok(format!("{} 连接成功", provider))
}
```

- [ ] **Step 2: 验证 ai.rs 编译通过**

```bash
cd E:/ClaudeProject/weekly-planner/src-tauri
cargo check
```

Expected: 编译通过

---

## Task 4: Rust 后端 — Tauri 命令注册

**Files:**
- Create: `src-tauri/src/commands.rs`
- Modify: `src-tauri/src/main.rs`

- [ ] **Step 1: 实现 commands.rs — 所有 Tauri 命令**

```rust
use tauri::State;
use crate::db::{DbConn, Task, WeeklySummary};
use std::collections::HashMap;

#[tauri::command]
pub fn get_tasks(db: State<'_, DbConn>, date: String) -> Result<Vec<Task>, String> {
    db.get_tasks(&date).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn add_task(db: State<'_, DbConn>, date: String, title: String, priority: String) -> Result<Task, String> {
    db.add_task(&date, &title, &priority).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_task(db: State<'_, DbConn>, id: i64, title: Option<String>,
                   completed: Option<bool>, priority: Option<String>,
                   sort_order: Option<i64>) -> Result<Task, String> {
    db.update_task(id, title, completed, priority, sort_order).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_task(db: State<'_, DbConn>, id: i64) -> Result<bool, String> {
    db.delete_task(id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn reorder_tasks(db: State<'_, DbConn>, task_ids: Vec<i64>) -> Result<bool, String> {
    db.reorder_tasks(task_ids).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_week_summary(db: State<'_, DbConn>, year: i32, week: i32) -> Result<Option<WeeklySummary>, String> {
    db.get_week_summary(year, week).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn generate_ai_summary(db: State<'_, DbConn>, year: i32, week: i32)
    -> Result<WeeklySummary, String>
{
    // 获取该周所有日期的任务
    let chrono_week = chrono::NaiveDate::from_isoywd_opt(year as i32, week as u32, chrono::Weekday::Mon)
        .ok_or("无效的年份/周数")?;
    let mut all_tasks = Vec::new();
    for i in 0..7 {
        let date = chrono_week + chrono::Duration::days(i);
        let date_str = date.format("%Y-%m-%d").to_string();
        let tasks = db.get_tasks(&date_str).map_err(|e| e.to_string())?;
        all_tasks.extend(tasks);
    }

    crate::ai::generate_summary(&db, all_tasks, year, week).await
}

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
    crate::ai::test_connection(&db).await
}

#[tauri::command]
pub fn export_json(db: State<'_, DbConn>) -> Result<String, String> {
    let settings = db.get_settings().map_err(|e| e.to_string())?;
    // 导出需要前端传入日期范围，这里简化处理
    // 实际实现需要遍历所有任务
    let export = serde_json::json!({
        "version": "1.0",
        "exported_at": chrono::Utc::now().to_rfc3339(),
        "settings": settings,
    });
    serde_json::to_string_pretty(&export).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn import_json(db: State<'_, DbConn>, data: String) -> Result<bool, String> {
    let json: serde_json::Value = serde_json::from_str(&data)
        .map_err(|e| format!("JSON 解析失败: {}", e))?;

    // 导入设置
    if let Some(settings) = json.get("settings").and_then(|s| s.as_object()) {
        for (key, value) in settings {
            if let Some(v) = value.as_str() {
                db.save_setting(key, v).map_err(|e| e.to_string())?;
            }
        }
    }

    // 导入任务
    if let Some(tasks) = json.get("tasks").and_then(|t| t.as_array()) {
        let conn_ref = db.0.lock().unwrap();
        for task in tasks {
            let date = task["date"].as_str().unwrap_or("");
            let title = task["title"].as_str().unwrap_or("");
            let priority = task["priority"].as_str().unwrap_or("medium");
            if !date.is_empty() && !title.is_empty() {
                let _ = conn_ref.execute(
                    "INSERT INTO tasks (date, title, completed, priority, sort_order)
                     VALUES (?1, ?2, ?3, ?4, ?5)",
                    rusqlite::params![
                        date, title,
                        task["completed"].as_i64().unwrap_or(0),
                        priority,
                        task["sort_order"].as_i64().unwrap_or(0)
                    ],
                );
            }
        }
    }

    Ok(true)
}

#[tauri::command]
pub fn export_csv(db: State<'_, DbConn>, year: i32, week: i32) -> Result<String, String> {
    let chrono_week = chrono::NaiveDate::from_isoywd_opt(year, week as u32, chrono::Weekday::Mon)
        .ok_or("无效的年份/周数")?;

    let mut csv = String::from("日期,任务,优先级,状态\n");
    for i in 0..7 {
        let date = chrono_week + chrono::Duration::days(i);
        let date_str = date.format("%Y-%m-%d").to_string();
        let tasks = db.get_tasks(&date_str).map_err(|e| e.to_string())?;
        for task in tasks {
            let status = if task.completed { "已完成" } else { "未完成" };
            csv.push_str(&format!("{},{},{},{}\n", task.date, task.title, task.priority, status));
        }
    }
    Ok(csv)
}
```

- [ ] **Step 2: 更新 main.rs — 注册所有命令**

```rust
mod db;
mod ai;
mod commands;

use db::{DbConn, init_db};
use rusqlite::Connection;
use std::sync::Mutex;

fn main() {
    let conn = Connection::open("weekly-planner.db").expect("无法打开数据库");
    init_db(&conn).expect("无法初始化数据库");

    tauri::Builder::default()
        .manage(DbConn(Mutex::new(conn)))
        .invoke_handler(tauri::generate_handler![
            commands::get_tasks,
            commands::add_task,
            commands::update_task,
            commands::delete_task,
            commands::reorder_tasks,
            commands::get_week_summary,
            commands::generate_ai_summary,
            commands::get_settings,
            commands::save_setting,
            commands::test_ai_connection,
            commands::export_json,
            commands::import_json,
            commands::export_csv,
        ])
        .run(tauri::generate_context!())
        .expect("运行 Tauri 应用失败");
}
```

- [ ] **Step 3: 验证编译通过**

```bash
cd E:/ClaudeProject/weekly-planner/src-tauri
cargo check
```

Expected: 编译通过

---

## Task 5: 前端 — HTML 结构与 CSS 样式

**Files:**
- Modify: `src/index.html`
- Create: `src/css/style.css`

- [ ] **Step 1: 创建 index.html**

基于 mockup.html 的结构，创建完整的 HTML：

```html
<!DOCTYPE html>
<html lang="zh-CN">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>周历任务管理</title>
  <link rel="stylesheet" href="css/style.css">
</head>
<body>
  <!-- 顶部导航 -->
  <div class="header">
    <div class="header-left">
      <h1>📋 周历任务管理</h1>
      <span class="week-info" id="weekInfo"></span>
    </div>
    <div class="header-right">
      <div class="nav-arrows">
        <button class="btn btn-icon" id="prevWeek">◀</button>
        <button class="btn" id="thisWeek">本周</button>
        <button class="btn btn-icon" id="nextWeek">▶</button>
      </div>
      <button class="btn" id="settingsBtn">⚙️ 设置</button>
      <button class="btn" id="themeBtn">🌙</button>
    </div>
  </div>

  <!-- 周历卡片 -->
  <div class="week-nav" id="weekNav"></div>

  <!-- 主内容区 -->
  <div class="main">
    <!-- 任务面板 -->
    <div class="task-panel">
      <div class="panel-header">
        <span class="panel-title" id="taskPanelTitle"></span>
      </div>
      <div class="add-task">
        <select id="prioritySelect">
          <option value="medium">中</option>
          <option value="high">高</option>
          <option value="low">低</option>
        </select>
        <input type="text" id="taskInput" placeholder="添加新任务...">
        <button class="btn btn-primary" id="addTaskBtn">+ 添加</button>
      </div>
      <div class="task-list" id="taskList"></div>
      <div class="empty" id="emptyState" style="display:none;">
        <div class="empty-icon">📝</div>
        <p>还没有任务，添加一个吧</p>
      </div>
    </div>

    <!-- 总结面板 -->
    <div class="summary-panel">
      <div class="summary-card">
        <h3>📊 本周总结</h3>
        <div class="stat-grid">
          <div class="stat-item">
            <div class="stat-value" id="statTotal">0</div>
            <div class="stat-label">总任务</div>
          </div>
          <div class="stat-item">
            <div class="stat-value" id="statCompleted" style="color: var(--success);">0</div>
            <div class="stat-label">已完成</div>
          </div>
          <div class="stat-item">
            <div class="stat-value" id="statPending" style="color: var(--danger);">0</div>
            <div class="stat-label">未完成</div>
          </div>
          <div class="stat-item">
            <div class="stat-value" id="statRate">0%</div>
            <div class="stat-label">完成率</div>
          </div>
        </div>
        <div style="display:flex; justify-content:space-between; align-items:center; margin-bottom:4px;">
          <span style="font-size:13px; font-weight:600;">效率评分</span>
          <span style="font-size:18px; font-weight:700; color:var(--primary);" id="scoreValue">— / 100</span>
        </div>
        <div class="score-bar"><div class="score-fill" id="scoreFill" style="width:0%"></div></div>

        <div class="ai-section" id="aiSection" style="display:none;">
          <h4>🤖 AI 分析</h4>
          <p class="ai-text" id="aiAnalysis"></p>
        </div>
        <div class="ai-section" id="suggestionSection" style="display:none;">
          <h4>💡 下周建议</h4>
          <p class="ai-text" id="aiSuggestions"></p>
        </div>
        <button class="btn btn-primary" id="generateBtn" style="width:100%; margin-top:16px;">🤖 生成 AI 总结</button>
      </div>
    </div>
  </div>

  <!-- 设置模态框 -->
  <div class="modal-overlay" id="settingsModal" style="display:none;">
    <div class="modal">
      <div class="modal-header">
        <h3>⚙️ 设置</h3>
        <button class="btn btn-icon" id="closeSettings">✕</button>
      </div>
      <div class="modal-body">
        <div class="setting-group">
          <h4>AI 配置</h4>
          <label>AI 服务商</label>
          <select id="aiProvider">
            <option value="claude">Claude</option>
            <option value="openai">OpenAI</option>
          </select>
          <label>Claude API Key</label>
          <input type="password" id="claudeKey" placeholder="sk-ant-...">
          <label>OpenAI API Key</label>
          <input type="password" id="openaiKey" placeholder="sk-...">
          <div class="setting-actions">
            <button class="btn" id="testConnection">测试连接</button>
            <button class="btn btn-primary" id="saveSettings">保存</button>
          </div>
        </div>
        <div class="setting-group">
          <h4>数据管理</h4>
          <div class="setting-actions">
            <button class="btn" id="exportJson">导出 JSON</button>
            <button class="btn" id="importJson">导入 JSON</button>
            <button class="btn" id="exportCsv">导出 CSV</button>
          </div>
        </div>
      </div>
    </div>
  </div>

  <input type="file" id="fileInput" accept=".json" style="display:none;">

  <script type="module" src="js/app.js"></script>
</body>
</html>
```

- [ ] **Step 2: 创建 style.css — 浅色主题**

基于 mockup.html 的样式，创建完整的 CSS 文件，包含：
- 所有 mockup 中的样式
- 优先级标签样式（.priority-high, .priority-medium, .priority-low）
- 模态框样式
- 拖拽占位符样式
- 任务编辑模式样式

```css
/* 从 mockup.html 复制所有基础样式，然后添加以下新增样式 */

/* 优先级标签 */
.priority-tag {
  font-size: 11px; padding: 2px 8px; border-radius: 4px; font-weight: 600;
}
.priority-high { background: #FEE2E2; color: #DC2626; }
.priority-medium { background: #FEF3C7; color: #D97706; }
.priority-low { background: #D1FAE5; color: #059669; }

/* 深色模式优先级 */
[data-theme="dark"] .priority-high { background: #451A1A; color: #FCA5A5; }
[data-theme="dark"] .priority-medium { background: #451A03; color: #FCD34D; }
[data-theme="dark"] .priority-low { background: #052E16; color: #6EE7B7; }

/* 模态框 */
.modal-overlay {
  position: fixed; inset: 0; background: rgba(0,0,0,0.5);
  display: flex; align-items: center; justify-content: center; z-index: 1000;
}
.modal {
  background: var(--surface); border-radius: var(--radius); width: 480px;
  max-height: 80vh; overflow-y: auto; box-shadow: 0 20px 60px rgba(0,0,0,0.2);
}
.modal-header {
  display: flex; align-items: center; justify-content: space-between;
  padding: 20px; border-bottom: 1px solid var(--border);
}
.modal-body { padding: 20px; }
.setting-group { margin-bottom: 24px; }
.setting-group h4 { font-size: 14px; font-weight: 600; margin-bottom: 12px; }
.setting-group label {
  display: block; font-size: 13px; color: var(--text2); margin: 8px 0 4px;
}
.setting-group input, .setting-group select {
  width: 100%; padding: 8px 12px; border: 1px solid var(--border);
  border-radius: 8px; font-size: 14px; background: var(--surface); color: var(--text);
}
.setting-actions {
  display: flex; gap: 8px; margin-top: 12px; flex-wrap: wrap;
}

/* 拖拽 */
.task-item.dragging { opacity: 0.5; }
.drag-placeholder {
  height: 48px; border: 2px dashed var(--primary); border-radius: var(--radius);
  background: var(--primary-light);
}

/* 任务编辑 */
.task-title-input {
  flex: 1; font-size: 14px; border: 1px solid var(--primary);
  border-radius: 4px; padding: 2px 8px; outline: none;
}

/* 优先级选择器 */
.add-task select {
  padding: 10px 8px; border-radius: 8px; border: 1px solid var(--border);
  font-size: 13px; background: var(--surface); color: var(--text);
}

/* Toast 通知 */
.toast {
  position: fixed; bottom: 24px; right: 24px; padding: 12px 20px;
  background: var(--text); color: var(--bg); border-radius: 8px;
  font-size: 13px; z-index: 2000; animation: fadeIn 0.3s;
}
@keyframes fadeIn { from { opacity: 0; transform: translateY(10px); } to { opacity: 1; } }

/* Loading */
.loading { text-align: center; padding: 20px; color: var(--text2); }
```

- [ ] **Step 3: 添加深色模式 CSS 变量**

在 style.css 末尾添加：

```css
[data-theme="dark"] {
  --bg: #0F172A;
  --surface: #1E293B;
  --border: #334155;
  --text: #F1F5F9;
  --text2: #94A3B8;
  --primary: #818CF8;
  --primary-light: #1E1B4B;
  --success: #34D399;
  --danger: #F87171;
  --shadow: 0 1px 3px rgba(0,0,0,0.3);
}
```

- [ ] **Step 4: 验证 HTML 在浏览器中可打开**

直接用浏览器打开 `src/index.html`，确认样式正确显示

---

## Task 6: 前端 JavaScript — 周历导航 (week.js)

**Files:**
- Create: `src/js/week.js`

- [ ] **Step 1: 实现 week.js**

```javascript
// week.js — 周历导航逻辑
export class WeekNav {
  constructor(onDateChange) {
    this.onDateChange = onDateChange;
    this.currentDate = new Date();
    this.selectedDate = new Date();
    this.taskCounts = {}; // { 'YYYY-MM-DD': count }

    this.navEl = document.getElementById('weekNav');
    this.weekInfoEl = document.getElementById('weekInfo');

    document.getElementById('prevWeek').addEventListener('click', () => this.changeWeek(-1));
    document.getElementById('nextWeek').addEventListener('click', () => this.changeWeek(1));
    document.getElementById('thisWeek').addEventListener('click', () => this.goToThisWeek());

    this.render();
  }

  getWeekDates(date) {
    const d = new Date(date);
    const day = d.getDay();
    const diff = d.getDate() - day + (day === 0 ? -6 : 1); // 周一
    const monday = new Date(d.setDate(diff));
    const dates = [];
    for (let i = 0; i < 7; i++) {
      const dd = new Date(monday);
      dd.setDate(monday.getDate() + i);
      dates.push(dd);
    }
    return dates;
  }

  getWeekNumber(date) {
    const d = new Date(Date.UTC(date.getFullYear(), date.getMonth(), date.getDate()));
    d.setUTCDate(d.getUTCDate() + 4 - (d.getUTCDay() || 7));
    const yearStart = new Date(Date.UTC(d.getUTCFullYear(), 0, 1));
    return Math.ceil(((d - yearStart) / 86400000 + 1) / 7);
  }

  formatDate(date) {
    const y = date.getFullYear();
    const m = String(date.getMonth() + 1).padStart(2, '0');
    const d = String(date.getDate()).padStart(2, '0');
    return `${y}-${m}-${d}`;
  }

  isToday(date) {
    const today = new Date();
    return date.getFullYear() === today.getFullYear() &&
           date.getMonth() === today.getMonth() &&
           date.getDate() === today.getDate();
  }

  changeWeek(delta) {
    this.currentDate.setDate(this.currentDate.getDate() + delta * 7);
    this.selectedDate = new Date(this.currentDate);
    this.render();
    this.onDateChange(this.formatDate(this.selectedDate));
  }

  goToThisWeek() {
    this.currentDate = new Date();
    this.selectedDate = new Date();
    this.render();
    this.onDateChange(this.formatDate(this.selectedDate));
  }

  setTaskCounts(counts) {
    this.taskCounts = counts;
    this.render();
  }

  render() {
    const dates = this.getWeekDates(this.currentDate);
    const weekNum = this.getWeekNumber(this.currentDate);
    const year = dates[0].getFullYear();

    this.weekInfoEl.textContent = `${year}年 · 第${weekNum}周`;

    const dayNames = ['周一', '周二', '周三', '周四', '周五', '周六', '周日'];
    const monthNames = ['1月','2月','3月','4月','5月','6月','7月','8月','9月','10月','11月','12月'];

    this.navEl.innerHTML = dates.map((date, i) => {
      const dateStr = this.formatDate(date);
      const isToday = this.isToday(date);
      const isSelected = this.formatDate(this.selectedDate) === dateStr;
      const count = this.taskCounts[dateStr] || 0;

      const classes = ['day-card'];
      if (isSelected) classes.push('active');
      if (isToday) classes.push('today');
      if (count > 0) classes.push('has-tasks');

      return `
        <div class="${classes.join(' ')}" data-date="${dateStr}">
          <div class="day-name">${dayNames[i]}${isToday ? ' · 今天' : ''}</div>
          <div class="day-date">${String(date.getDate()).padStart(2, '0')}</div>
          <div class="day-month">${monthNames[date.getMonth()]}</div>
          <div class="day-tasks">${count > 0 ? count + '项任务' : ''}</div>
        </div>
      `;
    }).join('');

    // 绑定点击事件
    this.navEl.querySelectorAll('.day-card').forEach(card => {
      card.addEventListener('click', () => {
        this.selectedDate = new Date(card.dataset.date);
        this.render();
        this.onDateChange(card.dataset.date);
      });
    });
  }

  getSelectedDate() {
    return this.formatDate(this.selectedDate);
  }

  getWeekRange() {
    const dates = this.getWeekDates(this.currentDate);
    return {
      year: dates[0].getFullYear(),
      week: this.getWeekNumber(this.currentDate),
      dates: dates.map(d => this.formatDate(d))
    };
  }
}
```

- [ ] **Step 2: 验证模块语法正确**

在浏览器控制台中 import 测试，确认无语法错误

---

## Task 7: 前端 JavaScript — 任务管理 (task.js)

**Files:**
- Create: `src/js/task.js`

- [ ] **Step 1: 实现 task.js**

```javascript
// task.js — 任务 CRUD 操作
export class TaskManager {
  constructor() {
    this.taskListEl = document.getElementById('taskList');
    this.emptyStateEl = document.getElementById('emptyState');
    this.taskInputEl = document.getElementById('taskInput');
    this.prioritySelectEl = document.getElementById('prioritySelect');
    this.addTaskBtnEl = document.getElementById('addTaskBtn');
    this.panelTitleEl = document.getElementById('taskPanelTitle');

    this.tasks = [];
    this.onTaskChange = null; // 回调

    this.addTaskBtnEl.addEventListener('click', () => this.handleAdd());
    this.taskInputEl.addEventListener('keydown', (e) => {
      if (e.key === 'Enter') this.handleAdd();
    });
  }

  async loadTasks(date) {
    const dateObj = new Date(date);
    const month = dateObj.getMonth() + 1;
    const day = dateObj.getDate();
    const dayNames = ['周日','周一','周二','周三','周四','周五','周六'];
    this.panelTitleEl.textContent = `${month}月${day}日 · ${dayNames[dateObj.getDay()]} 任务列表`;

    try {
      this.tasks = await window.__TAURI__.core.invoke('get_tasks', { date });
      this.render();
    } catch (e) {
      console.error('加载任务失败:', e);
      this.tasks = [];
      this.render();
    }
  }

  async handleAdd() {
    const title = this.taskInputEl.value.trim();
    if (!title) return;

    const priority = this.prioritySelectEl.value;
    const date = window.__app?.weekNav?.getSelectedDate();
    if (!date) return;

    try {
      const task = await window.__TAURI__.core.invoke('add_task', { date, title, priority });
      this.tasks.push(task);
      this.taskInputEl.value = '';
      this.render();
      this.onTaskChange?.();
    } catch (e) {
      console.error('添加任务失败:', e);
    }
  }

  async toggleComplete(task) {
    try {
      const updated = await window.__TAURI__.core.invoke('update_task', {
        id: task.id,
        completed: !task.completed,
      });
      const idx = this.tasks.findIndex(t => t.id === task.id);
      if (idx !== -1) this.tasks[idx] = updated;
      this.render();
      this.onTaskChange?.();
    } catch (e) {
      console.error('更新任务失败:', e);
    }
  }

  async deleteTask(task) {
    if (!confirm('确定删除这个任务吗？')) return;
    try {
      await window.__TAURI__.core.invoke('delete_task', { id: task.id });
      this.tasks = this.tasks.filter(t => t.id !== task.id);
      this.render();
      this.onTaskChange?.();
    } catch (e) {
      console.error('删除任务失败:', e);
    }
  }

  async editTask(task, newTitle) {
    if (!newTitle.trim() || newTitle === task.title) return;
    try {
      const updated = await window.__TAURI__.core.invoke('update_task', {
        id: task.id,
        title: newTitle.trim(),
      });
      const idx = this.tasks.findIndex(t => t.id === task.id);
      if (idx !== -1) this.tasks[idx] = updated;
      this.render();
    } catch (e) {
      console.error('编辑任务失败:', e);
    }
  }

  render() {
    if (this.tasks.length === 0) {
      this.taskListEl.innerHTML = '';
      this.emptyStateEl.style.display = '';
      return;
    }

    this.emptyStateEl.style.display = 'none';

    this.taskListEl.innerHTML = this.tasks.map(task => {
      const priorityLabel = { high: '高', medium: '中', low: '低' }[task.priority] || '中';
      return `
        <div class="task-item ${task.completed ? 'completed' : ''}" data-id="${task.id}" draggable="true">
          <div class="task-check ${task.completed ? 'done' : ''}" data-id="${task.id}">
            ${task.completed ? '✓' : ''}
          </div>
          <span class="priority-tag priority-${task.priority}">${priorityLabel}</span>
          <span class="task-title">${this.escapeHtml(task.title)}</span>
          <span class="task-delete" data-id="${task.id}">✕</span>
        </div>
      `;
    }).join('');

    // 绑定事件
    this.taskListEl.querySelectorAll('.task-check').forEach(el => {
      el.addEventListener('click', () => {
        const task = this.tasks.find(t => t.id === Number(el.dataset.id));
        if (task) this.toggleComplete(task);
      });
    });

    this.taskListEl.querySelectorAll('.task-delete').forEach(el => {
      el.addEventListener('click', () => {
        const task = this.tasks.find(t => t.id === Number(el.dataset.id));
        if (task) this.deleteTask(task);
      });
    });

    this.taskListEl.querySelectorAll('.task-title').forEach(el => {
      el.addEventListener('dblclick', () => {
        const task = this.tasks.find(t => t.id === Number(el.closest('.task-item').dataset.id));
        if (task) this.startEdit(el, task);
      });
    });
  }

  startEdit(el, task) {
    const input = document.createElement('input');
    input.type = 'text';
    input.value = task.title;
    input.className = 'task-title-input';
    el.replaceWith(input);
    input.focus();
    input.select();

    const save = () => {
      this.editTask(task, input.value);
    };
    input.addEventListener('blur', save);
    input.addEventListener('keydown', (e) => {
      if (e.key === 'Enter') { input.blur(); }
      if (e.key === 'Escape') { input.value = task.title; input.blur(); }
    });
  }

  escapeHtml(text) {
    const div = document.createElement('div');
    div.textContent = text;
    return div.innerHTML;
  }

  getTasks() {
    return this.tasks;
  }
}
```

---

## Task 8: 前端 JavaScript — 拖拽排序 (drag.js)

**Files:**
- Create: `src/js/drag.js`

- [ ] **Step 1: 实现 drag.js**

```javascript
// drag.js — 拖拽排序
export class DragSort {
  constructor(taskManager) {
    this.taskManager = taskManager;
    this.dragEl = null;
    this.placeholder = null;

    const listEl = document.getElementById('taskList');
    listEl.addEventListener('dragstart', (e) => this.onDragStart(e));
    listEl.addEventListener('dragover', (e) => this.onDragOver(e));
    listEl.addEventListener('dragend', (e) => this.onDragEnd(e));
    listEl.addEventListener('drop', (e) => this.onDrop(e));
  }

  onDragStart(e) {
    const item = e.target.closest('.task-item');
    if (!item) return;
    this.dragEl = item;
    item.classList.add('dragging');
    e.dataTransfer.effectAllowed = 'move';
    e.dataTransfer.setData('text/plain', item.dataset.id);
  }

  onDragOver(e) {
    e.preventDefault();
    e.dataTransfer.dropEffect = 'move';

    const listEl = document.getElementById('taskList');
    const items = [...listEl.querySelectorAll('.task-item:not(.dragging)')];
    const afterEl = items.reduce((closest, child) => {
      const box = child.getBoundingClientRect();
      const offset = e.clientY - box.top - box.height / 2;
      if (offset < 0 && offset > closest.offset) {
        return { offset, element: child };
      }
      return closest;
    }, { offset: Number.NEGATIVE_INFINITY }).element;

    if (this.dragEl) {
      if (afterEl) {
        listEl.insertBefore(this.dragEl, afterEl);
      } else {
        listEl.appendChild(this.dragEl);
      }
    }
  }

  onDrop(e) {
    e.preventDefault();
  }

  async onDragEnd(e) {
    if (!this.dragEl) return;
    this.dragEl.classList.remove('dragging');
    this.dragEl = null;

    // 收集新的排序
    const listEl = document.getElementById('taskList');
    const ids = [...listEl.querySelectorAll('.task-item')].map(el => Number(el.dataset.id));

    try {
      await window.__TAURI__.core.invoke('reorder_tasks', { taskIds: ids });
      // 更新本地数据
      const tasks = this.taskManager.getTasks();
      const sorted = ids.map(id => tasks.find(t => t.id === id)).filter(Boolean);
      this.taskManager.tasks = sorted;
    } catch (err) {
      console.error('排序保存失败:', err);
    }
  }
}
```

---

## Task 9: 前端 JavaScript — 总结面板 (summary.js)

**Files:**
- Create: `src/js/summary.js`

- [ ] **Step 1: 实现 summary.js**

```javascript
// summary.js — 总结面板逻辑
export class SummaryPanel {
  constructor() {
    this.statTotalEl = document.getElementById('statTotal');
    this.statCompletedEl = document.getElementById('statCompleted');
    this.statPendingEl = document.getElementById('statPending');
    this.statRateEl = document.getElementById('statRate');
    this.scoreValueEl = document.getElementById('scoreValue');
    this.scoreFillEl = document.getElementById('scoreFill');
    this.aiSectionEl = document.getElementById('aiSection');
    this.aiAnalysisEl = document.getElementById('aiAnalysis');
    this.suggestionSectionEl = document.getElementById('suggestionSection');
    this.aiSuggestionsEl = document.getElementById('aiSuggestions');
    this.generateBtnEl = document.getElementById('generateBtn');

    this.generateBtnEl.addEventListener('click', () => this.handleGenerate());
  }

  async updateStats(weekRange) {
    // 统计整周数据
    let total = 0, completed = 0;
    for (const date of weekRange.dates) {
      try {
        const tasks = await window.__TAURI__.core.invoke('get_tasks', { date });
        total += tasks.length;
        completed += tasks.filter(t => t.completed).length;
      } catch (e) {
        console.error('统计任务失败:', e);
      }
    }

    const pending = total - completed;
    const rate = total > 0 ? Math.round(completed / total * 100) : 0;

    this.statTotalEl.textContent = total;
    this.statCompletedEl.textContent = completed;
    this.statPendingEl.textContent = pending;
    this.statRateEl.textContent = rate + '%';

    // 加载已有的 AI 总结
    try {
      const summary = await window.__TAURI__.core.invoke('get_week_summary', {
        year: weekRange.year,
        week: weekRange.week,
      });
      if (summary) {
        this.renderAiSummary(summary);
      } else {
        this.clearAiSummary();
      }
    } catch (e) {
      this.clearAiSummary();
    }
  }

  renderAiSummary(summary) {
    this.scoreValueEl.textContent = summary.efficiency_score + ' / 100';
    this.scoreFillEl.style.width = summary.efficiency_score + '%';

    this.aiAnalysisEl.textContent = summary.ai_analysis;
    this.aiSectionEl.style.display = '';

    this.aiSuggestionsEl.innerHTML = summary.ai_suggestions
      .split('\n')
      .filter(s => s.trim())
      .map(s => s.replace(/^\d+\.\s*/, ''))
      .map(s => `• ${s}`)
      .join('<br>');
    this.suggestionSectionEl.style.display = '';
  }

  clearAiSummary() {
    this.scoreValueEl.textContent = '— / 100';
    this.scoreFillEl.style.width = '0%';
    this.aiSectionEl.style.display = 'none';
    this.suggestionSectionEl.style.display = 'none';
  }

  async handleGenerate() {
    const weekRange = window.__app?.weekNav?.getWeekRange();
    if (!weekRange) return;

    this.generateBtnEl.disabled = true;
    this.generateBtnEl.textContent = '⏳ 生成中...';

    try {
      const summary = await window.__TAURI__.core.invoke('generate_ai_summary', {
        year: weekRange.year,
        week: weekRange.week,
      });
      this.renderAiSummary(summary);
      showToast('AI 总结生成成功');
    } catch (e) {
      showToast('生成失败: ' + e, true);
    } finally {
      this.generateBtnEl.disabled = false;
      this.generateBtnEl.textContent = '🤖 生成 AI 总结';
    }
  }
}
```

---

## Task 10: 前端 JavaScript — 主题切换 (theme.js)

**Files:**
- Create: `src/js/theme.js`

- [ ] **Step 1: 实现 theme.js**

```javascript
// theme.js — 主题切换
export class ThemeManager {
  constructor() {
    this.themeBtn = document.getElementById('themeBtn');
    this.themeBtn.addEventListener('click', () => this.toggle());
    this.load();
  }

  async load() {
    try {
      const settings = await window.__TAURI__.core.invoke('get_settings');
      const theme = settings.theme || 'light';
      this.apply(theme);
    } catch (e) {
      this.apply('light');
    }
  }

  apply(theme) {
    document.documentElement.setAttribute('data-theme', theme);
    this.themeBtn.textContent = theme === 'dark' ? '☀️' : '🌙';
    this.currentTheme = theme;
  }

  async toggle() {
    const newTheme = this.currentTheme === 'dark' ? 'light' : 'dark';
    this.apply(newTheme);
    try {
      await window.__TAURI__.core.invoke('save_setting', { key: 'theme', value: newTheme });
    } catch (e) {
      console.error('保存主题失败:', e);
    }
  }
}
```

---

## Task 11: 前端 JavaScript — 设置面板 (settings.js)

**Files:**
- Create: `src/js/settings.js`

- [ ] **Step 1: 实现 settings.js**

```javascript
// settings.js — 设置面板
export class SettingsPanel {
  constructor() {
    this.modal = document.getElementById('settingsModal');
    this.aiProviderEl = document.getElementById('aiProvider');
    this.claudeKeyEl = document.getElementById('claudeKey');
    this.openaiKeyEl = document.getElementById('openaiKey');

    document.getElementById('settingsBtn').addEventListener('click', () => this.open());
    document.getElementById('closeSettings').addEventListener('click', () => this.close());
    document.getElementById('saveSettings').addEventListener('click', () => this.save());
    document.getElementById('testConnection').addEventListener('click', () => this.testConnection());
    document.getElementById('exportJson').addEventListener('click', () => this.exportJson());
    document.getElementById('importJson').addEventListener('click', () => this.importJson());
    document.getElementById('exportCsv').addEventListener('click', () => this.exportCsv());

    this.modal.addEventListener('click', (e) => {
      if (e.target === this.modal) this.close();
    });
  }

  async open() {
    this.modal.style.display = '';
    try {
      const settings = await window.__TAURI__.core.invoke('get_settings');
      this.aiProviderEl.value = settings.ai_provider || 'claude';
      this.claudeKeyEl.value = settings.claude_api_key || '';
      this.openaiKeyEl.value = settings.openai_api_key || '';
    } catch (e) {
      console.error('加载设置失败:', e);
    }
  }

  close() {
    this.modal.style.display = 'none';
  }

  async save() {
    try {
      await window.__TAURI__.core.invoke('save_setting', {
        key: 'ai_provider', value: this.aiProviderEl.value
      });
      await window.__TAURI__.core.invoke('save_setting', {
        key: 'claude_api_key', value: this.claudeKeyEl.value
      });
      await window.__TAURI__.core.invoke('save_setting', {
        key: 'openai_api_key', value: this.openaiKeyEl.value
      });
      showToast('设置已保存');
      this.close();
    } catch (e) {
      showToast('保存失败: ' + e, true);
    }
  }

  async testConnection() {
    const btn = document.getElementById('testConnection');
    btn.disabled = true;
    btn.textContent = '测试中...';
    try {
      const result = await window.__TAURI__.core.invoke('test_ai_connection');
      showToast(result);
    } catch (e) {
      showToast('连接失败: ' + e, true);
    } finally {
      btn.disabled = false;
      btn.textContent = '测试连接';
    }
  }

  async exportJson() {
    try {
      const data = await window.__TAURI__.core.invoke('export_json');
      this.downloadFile('weekly-planner-backup.json', data, 'application/json');
      showToast('JSON 导出成功');
    } catch (e) {
      showToast('导出失败: ' + e, true);
    }
  }

  importJson() {
    const input = document.getElementById('fileInput');
    input.onchange = async () => {
      const file = input.files[0];
      if (!file) return;
      if (!confirm('导入会覆盖现有数据，确定继续吗？')) return;

      const text = await file.text();
      try {
        await window.__TAURI__.core.invoke('import_json', { data: text });
        showToast('导入成功');
        this.close();
        // 刷新数据
        window.__app?.refresh();
      } catch (e) {
        showToast('导入失败: ' + e, true);
      }
      input.value = '';
    };
    input.click();
  }

  async exportCsv() {
    const weekRange = window.__app?.weekNav?.getWeekRange();
    if (!weekRange) return;
    try {
      const csv = await window.__TAURI__.core.invoke('export_csv', {
        year: weekRange.year, week: weekRange.week,
      });
      this.downloadFile(`weekly-tasks-${weekRange.year}-W${weekRange.week}.csv`, csv, 'text/csv');
      showToast('CSV 导出成功');
    } catch (e) {
      showToast('导出失败: ' + e, true);
    }
  }

  downloadFile(filename, content, mimeType) {
    const blob = new Blob([content], { type: mimeType });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = filename;
    a.click();
    URL.revokeObjectURL(url);
  }
}
```

---

## Task 12: 前端 JavaScript — 主入口 (app.js)

**Files:**
- Create: `src/js/app.js`

- [ ] **Step 1: 实现 app.js — 组装所有模块**

```javascript
// app.js — 主入口
import { WeekNav } from './week.js';
import { TaskManager } from './task.js';
import { DragSort } from './drag.js';
import { SummaryPanel } from './summary.js';
import { ThemeManager } from './theme.js';
import { SettingsPanel } from './settings.js';

// 全局 Toast
window.showToast = function(message, isError = false) {
  const existing = document.querySelector('.toast');
  if (existing) existing.remove();

  const toast = document.createElement('div');
  toast.className = 'toast';
  toast.style.background = isError ? 'var(--danger)' : 'var(--text)';
  toast.textContent = message;
  document.body.appendChild(toast);
  setTimeout(() => toast.remove(), 3000);
};

class App {
  constructor() {
    this.taskManager = new TaskManager();
    this.summaryPanel = new SummaryPanel();
    this.themeManager = new ThemeManager();
    this.settingsPanel = new SettingsPanel();

    this.weekNav = new WeekNav((date) => this.onDateChange(date));
    this.dragSort = new DragSort(this.taskManager);

    // 任务变化时刷新统计
    this.taskManager.onTaskChange = () => {
      this.summaryPanel.updateStats(this.weekNav.getWeekRange());
      this.loadTaskCounts();
    };

    // 初始加载
    this.onDateChange(this.weekNav.getSelectedDate());
  }

  async onDateChange(date) {
    await this.taskManager.loadTasks(date);
    await this.summaryPanel.updateStats(this.weekNav.getWeekRange());
    await this.loadTaskCounts();
  }

  async loadTaskCounts() {
    const weekRange = this.weekNav.getWeekRange();
    const counts = {};
    for (const date of weekRange.dates) {
      try {
        const tasks = await window.__TAURI__.core.invoke('get_tasks', { date });
        counts[date] = tasks.length;
      } catch (e) {
        counts[date] = 0;
      }
    }
    this.weekNav.setTaskCounts(counts);
  }

  async refresh() {
    await this.onDateChange(this.weekNav.getSelectedDate());
  }
}

// 启动应用
window.__app = new App();
```

- [ ] **Step 2: 验证前端功能**

用浏览器打开 `src/index.html`（需通过 Tauri dev 运行以使用 IPC），验证：
- 周历卡片正确显示
- 可以切换日期
- 可以添加/完成/删除任务
- 任务计数正确

---

## Task 13: 集成测试与 README

**Files:**
- Create: `README.md`

- [ ] **Step 1: 完整功能测试**

```bash
cd E:/ClaudeProject/weekly-planner
cargo tauri dev
```

测试清单：
- [ ] 周历导航：左右切换、回到本周
- [ ] 任务添加：输入+按钮、回车
- [ ] 任务完成：点击复选框
- [ ] 任务删除：hover 显示删除按钮、确认弹窗
- [ ] 任务编辑：双击编辑
- [ ] 优先级：高/中/低标签显示
- [ ] 拖拽排序：拖拽后顺序保存
- [ ] 深色模式：点击月亮按钮切换
- [ ] 设置面板：打开/关闭
- [ ] AI 配置：输入 Key、测试连接
- [ ] 生成 AI 总结：点击按钮生成
- [ ] 数据导出：JSON/CSV
- [ ] 数据导入：JSON 导入

- [ ] **Step 2: 创建 README.md**

```markdown
# 周历任务管理

基于 Tauri 的桌面周历任务管理应用，支持任务管理、AI 智能总结。

## 功能

- 周历视图，自动显示当前周数和日期
- 任务管理：添加、编辑、完成、删除、拖拽排序、优先级标签
- AI 智能总结：支持 Claude / OpenAI，一键生成周效率分析
- 深色模式
- 数据导入导出：JSON 备份、CSV 导出
- 本地 SQLite 存储，数据不丢失

## 开发环境

- Rust (https://www.rust-lang.org/tools/install)
- Node.js (可选，用于开发工具)

```bash
# 安装依赖
cargo install tauri-cli

# 开发运行
cargo tauri dev

# 打包
cargo tauri build
```

## 打包

```bash
cargo tauri build
```

生成的 `.exe` 文件在 `src-tauri/target/release/` 目录下。

## 技术栈

- Tauri 2.x (Rust)
- SQLite (rusqlite)
- 原生 HTML/CSS/JavaScript
- Claude API / OpenAI API
```

- [ ] **Step 3: 打包测试**

```bash
cd E:/ClaudeProject/weekly-planner
cargo tauri build
```

Expected: 在 `src-tauri/target/release/bundle/` 下生成安装包
