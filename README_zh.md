<p align="center">
  <img src="assets/logo.svg" width="128" height="128" alt="Agent Model Manager Logo">
</p>

# OpenClaw Agent 代理模型管理器

> [英文版 / English version](README.md)

OpenClaw Agent Model Manager 是一款基于 Tauri v2 + React 的跨平台高性能桌面客户端。它专为图形化管理 OpenClaw 路由网关的 LLM 模型而设计，能够无缝读写配置文件、测试模型延迟，并具备良好的模块化设计，以便于后续集成 Hermes 和 Pi 等多 Agent 框架。

## 核心特性

- **可视化 CRUD 管理**：支持模型新增、删除，以及一键启用/禁用状态切换（采用侧载 Metadata 机制，不影响原本的配置文件结构）。
- **生命周期管控**：支持一键启动、终止及热重启（Hot-Restart）本地 OpenClaw 守护进程，使配置变更实时生效。
- **Provider 动态抓取**：自动从 `docs.openclaw.ai/providers` 抓取最新支持的 Provider 列表，同时具备高质量本地 Fallback 缓存以保证断网下的连通。
- **延迟与连通性校验**：向目标 API 发送超轻量级无 Token 损耗的探测请求，可视化测量各模型连接耗时及故障排查。
- **自定义订阅导入**：支持解析标准的 OpenAI `/v1/models`、包含 `models` 键的 JSON，或纯 JSON 字符串数组格式，实现下游模型一键导入。

## 项目构建与测试 (TDD)

本项目严格贯彻测试驱动开发（TDD）理念：

```bash
# 运行 Rust 后端单元测试与集成测试
cd src-tauri
cargo test

# 启动本地开发热更新环境
npm install
npm run tauri dev
```

## 技术架构文档

内部设计方案及逻辑持久化安全原则请参阅 `docs` 目录：

- [技术架构与设计文档](docs/architecture.md)

## 自动化流水线 (CI/CD)

- **单元测试 CI**：每次推送（Push）与拉取请求（PR）都将触发 `cargo test` 以确保代码合规。
- **跨平台多矩阵构建**：打上 Tag 时将触发 Actions，在 Windows, macOS, Linux 环境中并发构建出 `.msi`, `.dmg`, `.deb` 和 `.AppImage` 生产包。
