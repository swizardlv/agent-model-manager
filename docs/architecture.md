# Agent Model Manager 架构设计

本项目是一个基于 Tauri v2 框架的跨平台桌面客户端，旨在简化对 OpenClaw（以及未来 Hermes, Pi 等 Agent）的模型与配置管理。

## 1. 目录布局与模块化设计

为了支持未来对 Hermes 和 Pi 等多 Agent 系统的易扩展性，项目采用了高内聚、低耦合的模块化设计：

```
agent-model-manager/
├── Cargo.toml
├── package.json
├── docs/                      # 架构及开发文档 (中文)
│   └── architecture.md
├── src/                       # 前端 React + TypeScript + Vanilla CSS 源码
│   ├── main.tsx
│   ├── App.tsx
│   ├── index.css              # 全局设计系统及主题变量
│   └── components/            # UI 组件 (Glassmorphism 磨砂玻璃风格)
└── src-tauri/                 # Rust 后端源码
    ├── Cargo.toml
    ├── src/
    │   ├── main.rs            # Tauri 命令分发与入口
    │   ├── config/            # 配置文件读写与 CRUD 模块
    │   │   ├── mod.rs
    │   │   ├── schema.rs      # openclaw.json 的 Rust 结构体定义
    │   │   └── manager.rs     # 配置生命周期与状态持久化
    │   ├── scraper/           # 网页爬虫模块 (docs.openclaw.ai/providers)
    │   │   ├── mod.rs
    │   │   └── parser.rs
    │   ├── validator/         # LLM 连通性验证模块
    │   │   └── mod.rs
    │   └── lifecycle/         # OpenClaw 进程控制与 Hot-Restart 模块
    │       └── mod.rs
    └── tests/                 # 集成测试集 (TDD)
        └── integration_tests.rs
```

## 2. 核心功能设计

### 2.1 路径与配置管理 (`src-tauri/src/config`)
- 默认配置文件路径为 `~/.openclaw/openclaw.json`。
- 使用 `json5` 库进行解析，以处理用户可能手写的注释与尾部逗号；写回时输出标准的 JSON，以确保与 OpenClaw 核心验证器的兼容。
- **配置持久化安全原则**：OpenClaw 启动时会对 JSON Schema 进行严格的强校验。任何未知 Key（如自定义的 `enabled` 状态）都将导致启动失败。因此，本项目设计了 `metadata` 侧载机制（持久化在 `~/.openclaw/model_manager_metadata.json` 中），记录被禁用的模型/Provider 列表等管理信息。在修改主配置文件时，将禁用的模型从 `openclaw.json` 的活动列表或 fallback 中移除，但保留 `models.providers` 块，从而实现“不删除配置块的情况下切换可用状态”。

### 2.2 Provider 爬虫 (`src-tauri/src/scraper`)
- 周期性或按需拉取 `https://docs.openclaw.ai/providers`。
- 解析 HTML 内容，抓取当前 OpenClaw 支持 of Provider 的完整清单（名称、链接）。
- **内置容灾机制**：若网络请求受阻或目标网页格式发生剧烈改动，将退回到本地内置的主流 Provider & Model 数据库，确保基本功能的可用。

### 2.3 模型连通性校验 (`src-tauri/src/validator`)
- 针对用户配置的各模型执行快速连通性测试。
- 支持标准 OpenAI/OpenRouter API 规范。通过轻量探测请求（例如带零 token 消耗的敏感性测试或获取模型列表 `/v1/models`）检测 API Key 及其 Endpoint 的有效性，向前端实时返回状态码及耗时。

### 2.4 生命周期管理 (`src-tauri/src/lifecycle`)
- 对本地 OpenClaw Agent 进行管理：
  - 若是由本应用启动的 OpenClaw，则保存其子进程 PID，变更配置时通过发送 `SIGHUP` 信号或重启子进程实现 Hot-Restart。
  - 支持向用户提供可视化的重启按钮以及状态指示灯。
