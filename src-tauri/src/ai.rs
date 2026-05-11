use serde::{Deserialize, Serialize};

use crate::db::{DbConn, Task, WeeklySummary};

#[derive(Debug, Serialize, Deserialize)]
pub struct AiResult {
    pub efficiency_score: i32,
    pub analysis: String,
    pub suggestions: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PlannedTask {
    pub date: String,
    pub title: String,
    pub priority: String,
    pub detail: String,
}

fn build_prompt(tasks: &[Task]) -> String {
    let tasks_json =
        serde_json::to_string(tasks).unwrap_or_else(|_| "[]".to_string());

    format!(
        r#"你是一个专业的效率管理顾问。请根据以下本周任务数据，生成一份结构化的工作总结。
任务数据：
{tasks_json}
请严格输出以下 JSON 格式：
{{"efficiency_score": 0-100的整数, "analysis": "未完成任务的原因分析（100-200字，中文）", "suggestions": "下周改进建议（3-5条，中文，每条一行）"}}
评分标准：完成率权重40%，任务分布均匀度权重30%，高优先级任务完成率权重30%
只输出 JSON，不要输出其他内容。"#
    )
}

fn build_plan_prompt(
    goal: &str,
    week_dates: &[String],
    existing_tasks_json: &str,
    history_json: &str,
) -> String {
    let dates_str = week_dates.join(", ");

    format!(
        r#"你是一个任务规划助手。用户有一个目标，需要你帮忙拆解成具体任务并分配到本周的每一天。

用户目标：
{goal}

本周日期：
{dates_str}

本周已有任务：
{existing_tasks_json}

历史任务记录（前几周）：
{history_json}

规则：
1. 将目标拆解为具体的、可执行的每日任务
2. 每天可以安排多个任务（2-4个），合理分配工作量
3. 任务合理分配到本周的每一天（周一到周日），不要把所有任务堆在一天
4. 考虑已有任务，避免重复，合理安排时间
5. 如果目标在一周内无法完成，只规划本周能完成的部分，剩余的说明需要后续继续
6. 每个任务设置优先级：high/medium/low
7. 任务标题用中文，简洁明了（10-20字）
8. 每个任务必须附带详细说明（detail），写清楚具体怎么做、分几步完成、注意事项等（50-100字，中文）

请严格输出以下 JSON 格式，不要输出其他内容：
{{"tasks": [{{"date": "2026-05-11", "title": "任务标题", "priority": "medium", "detail": "具体怎么做，分几步，注意事项"}}], "note": "补充说明，如目标超出一周需要继续规划的情况"}}"#
    )
}

fn parse_ai_result(content: &str) -> Result<AiResult, String> {
    let json_str = if let (Some(start), Some(end)) =
        (content.find('{'), content.rfind('}'))
    {
        &content[start..=end]
    } else {
        content
    };

    serde_json::from_str::<AiResult>(json_str).map_err(|e| {
        format!("AI 返回内容解析失败: {} — 原始内容: {}", e, content)
    })
}

fn parse_plan_result(content: &str) -> Result<(Vec<PlannedTask>, String), String> {
    let json_str = if let (Some(start), Some(end)) =
        (content.find('{'), content.rfind('}'))
    {
        &content[start..=end]
    } else {
        content
    };

    let value: serde_json::Value =
        serde_json::from_str(json_str).map_err(|e| {
            format!("AI 规划结果解析失败: {} — 原始内容: {}", e, content)
        })?;

    let tasks = value["tasks"]
        .as_array()
        .ok_or_else(|| format!("缺少 tasks 字段: {}", json_str))?;

    let planned: Vec<PlannedTask> = tasks
        .iter()
        .filter_map(|t| {
            let date = t["date"].as_str()?;
            let title = t["title"].as_str()?;
            let priority = t["priority"].as_str().unwrap_or("medium");
            let detail = t["detail"].as_str().unwrap_or("");
            Some(PlannedTask {
                date: date.to_string(),
                title: title.to_string(),
                priority: priority.to_string(),
                detail: detail.to_string(),
            })
        })
        .collect();

    let note = value["note"]
        .as_str()
        .unwrap_or("")
        .to_string();

    Ok((planned, note))
}

async fn call_api_raw(
    base_url: &str,
    api_key: &str,
    model: &str,
    prompt: &str,
    max_tokens: u32,
) -> Result<String, String> {
    let client = reqwest::Client::new();

    let body = serde_json::json!({
        "model": model,
        "max_tokens": max_tokens,
        "messages": [
            { "role": "user", "content": prompt }
        ]
    });

    let url = format!("{}/chat/completions", base_url.trim_end_matches('/'));

    let resp = client
        .post(&url)
        .header("Authorization", format!("Bearer {}", api_key))
        .header("Content-Type", "application/json")
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("API 请求失败: {}", e))?;

    let resp_json: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| format!("API 响应解析失败: {}", e))?;

    resp_json["choices"][0]["message"]["content"]
        .as_str()
        .map(|s| s.to_string())
        .ok_or_else(|| {
            format!(
                "API 响应格式异常: {}",
                serde_json::to_string_pretty(&resp_json).unwrap_or_default()
            )
        })
}

fn get_ai_settings(
    settings: &std::collections::HashMap<String, String>,
) -> Result<(String, String, String), String> {
    let base_url = settings
        .get("ai_base_url")
        .cloned()
        .unwrap_or_default();
    let api_key = settings
        .get("ai_api_key")
        .cloned()
        .unwrap_or_default();
    let model = settings
        .get("ai_model")
        .cloned()
        .unwrap_or_default();

    if base_url.is_empty() {
        return Err("API Base URL 未配置，请在设置中填写".to_string());
    }
    if api_key.is_empty() {
        return Err("API Key 未配置，请在设置中填写".to_string());
    }
    if model.is_empty() {
        return Err("模型名称未配置，请在设置中填写".to_string());
    }

    Ok((base_url, api_key, model))
}

pub async fn generate_summary(
    db: &DbConn,
    tasks: Vec<Task>,
    year: i32,
    week: i32,
) -> Result<WeeklySummary, String> {
    let settings = db.get_settings().map_err(|e| e.to_string())?;
    let (base_url, api_key, model) = get_ai_settings(&settings)?;

    let prompt = build_prompt(&tasks);
    let raw = call_api_raw(&base_url, &api_key, &model, &prompt, 1024).await?;
    let result = parse_ai_result(&raw)?;

    let total = tasks.len() as i32;
    let completed = tasks.iter().filter(|t| t.completed).count() as i32;

    let summary = db
        .save_week_summary(
            year,
            week,
            total,
            completed,
            result.efficiency_score,
            &result.analysis,
            &result.suggestions,
        )
        .map_err(|e| e.to_string())?;

    Ok(summary)
}

pub async fn test_connection(db: &DbConn) -> Result<String, String> {
    let settings = db.get_settings().map_err(|e| e.to_string())?;
    let (base_url, api_key, model) = get_ai_settings(&settings)?;

    call_api_raw(&base_url, &api_key, &model, "请回复 OK", 32).await?;
    Ok("连接成功".to_string())
}

pub async fn generate_plan(
    db: &DbConn,
    goal: String,
    week_dates: Vec<String>,
    existing_tasks: Vec<Task>,
    history_tasks: Vec<Task>,
) -> Result<(Vec<PlannedTask>, String), String> {
    let settings = db.get_settings().map_err(|e| e.to_string())?;
    let (base_url, api_key, model) = get_ai_settings(&settings)?;

    let existing_json =
        serde_json::to_string(&existing_tasks).unwrap_or_else(|_| "[]".to_string());
    let history_json =
        serde_json::to_string(&history_tasks).unwrap_or_else(|_| "[]".to_string());

    let prompt = build_plan_prompt(&goal, &week_dates, &existing_json, &history_json);
    let raw = call_api_raw(&base_url, &api_key, &model, &prompt, 2048).await?;
    parse_plan_result(&raw)
}
