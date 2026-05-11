# Weekly Planner - 周历任务管理 + AI 自动总结

一个基于 Tauri 的桌面端周历任务管理应用，支持任务管理、周总结和 AI 智能分析。

## 功能特性

- **周历视图** - 自动显示当前年份、周数，支持周一到周日切换
- **任务管理** - 添加、完成、删除每日任务，数据本地持久化存储
- **AI 总结** - 一键生成本周总结，包含完成率统计、效率评分、改进建议
- **本地存储** - 所有数据存储在本地 SQLite 数据库，隐私安全
- **桌面应用** - 基于 Tauri 构建，轻量、高性能

## 技术栈

- **前端**: HTML + CSS + JavaScript
- **后端**: Rust (Tauri)
- **数据库**: SQLite (本地存储)
- **打包**: Tauri (支持 Windows / macOS / Linux)

## 开发

### 环境要求

- [Rust](https://rustup.rs/)
- [Node.js](https://nodejs.org/) (可选，用于前端开发)
- Tauri CLI: `cargo install tauri-cli`

### 运行

```bash
# 开发模式
cargo tauri dev

# 构建生产版本
cargo tauri build
```

## 项目结构

```
weekly-planner/
├── src/                  # 前端源码
│   ├── index.html
│   ├── css/style.css
│   └── js/
│       ├── app.js        # 主逻辑
│       ├── db.js         # 数据库操作
│       ├── task.js       # 任务管理
│       ├── week.js       # 周历逻辑
│       ├── summary.js    # 总结与 AI 分析
│       ├── plan.js       # 计划功能
│       ├── settings.js   # 设置
│       ├── theme.js      # 主题切换
│       └── drag.js       # 拖拽排序
├── src-tauri/            # Tauri 后端 (Rust)
│   ├── src/
│   │   ├── main.rs
│   │   ├── db.rs         # 数据库操作
│   │   ├── commands.rs   # Tauri 命令
│   │   └── ai.rs         # AI 分析逻辑
│   └── tauri.conf.json
├── mockup.html           # UI 原型
└── requirement.txt       # 需求文档
```

## License

MIT
