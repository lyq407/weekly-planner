mod db;
mod ai;
mod commands;

use db::{DbConn, init_db};
use rusqlite::Connection;
use std::fs;
use std::sync::Mutex;

fn main() {
    let db_dir = dirs::data_dir()
        .expect("无法获取数据目录")
        .join("com.weekly-planner.app");
    fs::create_dir_all(&db_dir).expect("无法创建数据目录");
    let db_path = db_dir.join("weekly-planner.db");

    // Migrate: copy old DB from src-tauri if new DB doesn't exist
    if !db_path.exists() {
        let old_db = std::path::Path::new("weekly-planner.db");
        if old_db.exists() {
            let _ = fs::copy(old_db, &db_path);
        }
    }

    let conn = Connection::open(&db_path).expect("无法打开数据库");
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
            commands::generate_plan,
            commands::get_plan_history,
            commands::delete_plan_history,
        ])
        .run(tauri::generate_context!())
        .expect("运行 Tauri 应用失败");
}
