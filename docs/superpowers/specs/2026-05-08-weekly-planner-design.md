# 周历任务管理 + AI 自动总结 — 设计文档

## 概述

一个基于 Tauri 的桌面应用，提供周历视图、任务管理、AI 智能总结功能。界面中文，数据本地存储，支持 Claude/OpenAI 可切换的 AI 分析。

## 技术栈

- **前端**: HTML + CSS + JavaScript（原生，无框架）
- **桌面框架**: Tauri 2.x（Rust 后端）
- **数据库**: SQLite（通过 Tauri 后端操作）
- **AI**: Claude API / OpenAI API（可切换，通过后端代理调用）

## 项目结构

```
weekly-planner/
├── src-tauri/                 # Tauri 后端 (Rust)
│   ├── src/
│   │   ├── main.rs            # 入口，注册命令
│   │   ├── db.rs              # SQLite 数据库操作
│   │   ├── ai.rs              # AI API 代理调用
│   │   └── commands.rs        # Tauri 命令（前端调用的接口）
│   ├── Cargo.toml
│   └── tauri.conf.json
├── src/                       # 前端
│   ├── index.html             # 主页面
│   ├── css/
│   │   └── style.css          # 样式（含深色模式）
│   ├── js/
│   │   ├── app.js             # 主逻辑、状态管理
│   │   ├── task.js            # 任务相关操作
│   │   ├── week.js            # 周历导航逻辑
│   │   ├── summary.js         # 总结面板逻辑
│   │   ├── ai.js              # AI 调用封装
│   │   ├── settings.js        # 设置面板
│   │   ├── theme.js           # 主题切换
│   │   └── drag.js            # 拖拽排序
│   └── assets/                # 图标等静态资源
└── README.md
```

## 数据库设计

SQLite 数据库包含 3 张表：

### tasks 表 — 任务存储

| 字段 | 类型 | 说明 |
|------|------|------|
| id | INTEGER PK | 自增主键 |
| date | TEXT | 日期 (YYYY-MM-DD) |
| title | TEXT | 任务内容 |
| completed | INTEGER | 0=未完成, 1=已完成 |
| priority | TEXT | 'high'/'medium'/'low' |
| sort_order | INTEGER | 拖拽排序序号 |
| created_at | TEXT | 创建时间 |
| updated_at | TEXT | 更新时间 |

### weekly_summaries 表 — AI 周总结

| 字段 | 类型 | 说明 |
|------|------|------|
| id | INTEGER PK | 自增主键 |
| year | INTEGER | 年份 |
| week_number | INTEGER | 周数 |
| total_tasks | INTEGER | 总任务数 |
| completed_tasks | INTEGER | 已完成数 |
| efficiency_score | INTEGER | 效率评分 0-100 |
| ai_analysis | TEXT | AI 分析文本 |
| ai_suggestions | TEXT | 下周建议文本 |
| created_at | TEXT | 生成时间 |

### settings 表 — 配置存储

| 字段 | 类型 | 说明 |
|------|------|------|
| key | TEXT PK | 配置键名 |
| value | TEXT | 配置值 |

settings 存储内容：
- `ai_provider`: 'claude' 或 'openai'
- `claude_api_key`: Claude API Key
- `openai_api_key`: OpenAI API Key
- `theme`: 'light' 或 'dark'

## UI 与交互设计

基于 mockup.html 的视觉设计，完善以下交互：

### 顶部导航
- 左右箭头切换上/下周，「本周」按钮快速回到当前周
- 显示 `XXXX年 · 第XX周`

### 周历卡片（周一到周日）
- 点击切换到对应日期的任务面板
- 今天高亮显示（蓝色边框）
- 有任务的日期显示 `X项任务`（绿色文字）
- 有未完成任务的日期显示提醒标记

### 任务面板
- **添加任务**：输入框 + 添加按钮，回车也可提交
- **任务编辑**：双击任务文字进入编辑模式，失焦或回车保存
- **优先级**：添加时可选择优先级（高/中/低），用红/橙/绿标签区分
- **拖拽排序**：按住任务可拖拽调整顺序，释放后保存排序
- **完成/取消**：点击圆形复选框切换完成状态
- **删除**：hover 显示删除按钮，点击后弹出确认框

### 总结面板（右侧）
- 实时统计当前周的总任务、已完成、未完成、完成率
- 效率评分进度条（0-100）
- 点击「生成 AI 总结」按钮调用 AI 分析
- AI 总结内容：效率评分 + 未完成原因分析 + 下周建议
- 总结结果保存到数据库，同一周可重复生成（覆盖旧数据）

### 设置面板（模态弹窗）
- **AI 配置**：
  - 下拉选择服务商（Claude / OpenAI）
  - 输入 API Key（密码输入框）
  - 「测试连接」按钮验证 API Key 是否有效
  - 保存按钮
- **主题切换**：浅色/深色模式开关
- **数据管理**：
  - 「导出 JSON」按钮 — 导出全部数据
  - 「导入 JSON」按钮 — 从文件导入（会提示覆盖确认）
  - 「导出 CSV」按钮 — 导出当前周任务

### 深色模式
- 使用 CSS 变量（`--bg`, `--surface`, `--text` 等）实现
- `[data-theme="dark"]` 选择器覆盖颜色值
- 偏好存储在 settings 表，应用启动时自动加载

## AI 集成设计

### 调用流程

1. 前端收集当前周所有任务数据（标题、完成状态、优先级、创建/完成时间）
2. 通过 Tauri IPC 调用 `generate_ai_summary` 命令
3. 后端从 settings 表读取 AI 服务商和 API Key
4. 后端构造 prompt，代理调用对应 AI API
5. 解析返回的 JSON 结果
6. 保存到 weekly_summaries 表
7. 返回结果给前端渲染

### Prompt 设计

```
你是一个专业的效率管理顾问。请根据以下本周任务数据，生成一份结构化的工作总结。

任务数据：
[JSON 格式的任务列表]

请严格输出以下 JSON 格式：
{
  "efficiency_score": 0-100的整数,
  "analysis": "未完成任务的原因分析（100-200字，中文）",
  "suggestions": "下周改进建议（3-5条，中文，每条一行）"
}

评分标准：
- 完成率权重 40%
- 任务分布均匀度权重 30%（避免任务堆积在某天）
- 高优先级任务完成率权重 30%
```

### API 端点

- **Claude**: `POST https://api.anthropic.com/v1/messages`
  - Header: `x-api-key`, `anthropic-version: 2023-06-01`, `content-type: application/json`
  - Body: `{"model": "claude-haiku-4-5-20251001", "max_tokens": 1024, "messages": [{"role": "user", "content": prompt}]}`
- **OpenAI**: `POST https://api.openai.com/v1/chat/completions`
  - Header: `Authorization: Bearer <key>`, `Content-Type: application/json`
  - Body: `{"model": "gpt-4o-mini", "max_tokens": 1024, "messages": [{"role": "user", "content": prompt}]}`

### 安全考虑

- API Key 存储在本地 SQLite，不上传任何地方
- 所有网络请求通过 Tauri 后端发起，前端无法直接访问 Key
- API Key 在设置面板中用密码输入框显示

## Tauri 后端命令

### 任务操作

- `get_tasks(date: String) -> Vec<Task>` — 获取某天的任务列表
- `add_task(date: String, title: String, priority: String) -> Task` — 添加任务
- `update_task(id: i64, title: Option<String>, completed: Option<bool>, priority: Option<String>, sort_order: Option<i64>) -> Task` — 更新任务
- `delete_task(id: i64) -> bool` — 删除任务
- `reorder_tasks(task_ids: Vec<i64>) -> bool` — 批量更新排序

### 周总结

- `get_week_summary(year: i32, week: i32) -> Option<WeeklySummary>` — 获取已保存的周总结
- `generate_ai_summary(year: i32, week: i32) -> WeeklySummary` — 调用 AI 生成总结

### 设置

- `get_settings() -> HashMap<String, String>` — 获取所有配置
- `save_setting(key: String, value: String) -> bool` — 保存配置
- `test_ai_connection() -> Result<String, String>` — 测试 AI API 连通性

### 数据管理

- `export_json() -> String` — 导出全部数据为 JSON 字符串
- `import_json(data: String) -> Result<bool, String>` — 从 JSON 导入数据
- `export_csv(year: i32, week: i32) -> String` — 导出某周任务为 CSV 字符串

## 数据导入导出格式

### JSON 格式

```json
{
  "version": "1.0",
  "exported_at": "2026-05-08T12:00:00Z",
  "tasks": [
    {
      "date": "2026-05-04",
      "title": "完成方案设计",
      "completed": 1,
      "priority": "high",
      "sort_order": 0,
      "created_at": "2026-05-04T09:00:00Z",
      "updated_at": "2026-05-04T15:00:00Z"
    }
  ],
  "summaries": [...],
  "settings": {
    "ai_provider": "claude",
    "theme": "light"
  }
}
```

### CSV 格式

```csv
日期,任务,优先级,状态
2026-05-04,完成方案设计,high,已完成
2026-05-04,团队周会,medium,已完成
```
