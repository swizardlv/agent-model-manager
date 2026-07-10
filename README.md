<p align="center">
  <img src="assets/logo.svg" width="128" height="128" alt="Agent Model Manager Logo">
</p>

# OpenClaw Agent Model Manager

> [Read this in Chinese / 切换至中文版](README_zh.md)

OpenClaw Agent Model Manager is a high-performance, cross-platform desktop application based on Tauri v2 and React. It is designed to visually configure, validate, and manage LLM models for OpenClaw routing gateways, with clean extensibility for future agent frameworks (such as Hermes and Pi).

## Key Features

- **Configuration CRUD**: Visually add, modify, delete, and enable/disable LLM models.
- **Daemon Lifecycle Management**: Start, stop, and hot-restart the OpenClaw agent instance.
- **Provider Scraper**: Dynamically fetch supported providers and models from docs.openclaw.ai.
- **Model Test System**: Perform light round-trip latency checks (connectivity validation) for each active LLM.
- **Subscription Support**: Import downstream lists directly from custom JSON arrays or OpenAI-compatible `/v1/models` endpoints.

## Development & Testing (TDD)

This project strictly adheres to Test-Driven Development (TDD).

```bash
# Run Rust Backend unit and integration tests
cd src-tauri
cargo test

# Run Frontend Development Server
npm install
npm run tauri dev
```

## Documentation

All internal architecture plans, design decisions, and database JSON details can be found under the docs folder (written in Chinese):

- [Architecture & Design Decisions](docs/architecture.md)

## CI/CD Workflow

- **TDD Enforcement (GitHub Actions)**: Runs `cargo test` on every push/PR.
- **Matrix Release Builds**: Automatically builds and packages `.dmg` (macOS), `.msi` (Windows), and `.deb`/`.AppImage` (Linux) upon tag releases.
