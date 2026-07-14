# 修复版本更新重复提示的 Bug

## 问题表现
用户在点击“立即升级”并提示正在升级后，应用重启。然而重启后系统再次提示需要升级。与此同时，用户在应用主界面看到版本号已经是 `v2.3.0`。

## 原因分析
经过分析代码和配置文件，发现导致该问题的原因是当前版本号获取的来源不一致：
1. **主界面显示的版本号**：
   在 [App.tsx](file:///Users/swizard/code/agent-model-manager/src/App.tsx) 中，主界面通过调用 Tauri 的 `getVersion()` API 获取应用版本号。在打包环境中，该 API 获取的是 [tauri.conf.json](file:///Users/swizard/code/agent-model-manager/src-tauri/tauri.conf.json) 中配置的版本号，即 `"2.3.0"`。因此主界面正确显示了 `v2.3.0`。
2. **后端更新检测的版本号**：
   在 [updater.rs](file:///Users/swizard/code/agent-model-manager/src-tauri/src/updater.rs) 的 `check_for_update_cmd` 命令中，当前版本号是通过 Rust 编译期宏 `env!("CARGO_PKG_VERSION")` 获取的。该宏读取的是 [Cargo.toml](file:///Users/swizard/code/agent-model-manager/src-tauri/Cargo.toml) 中配置的 `version` 字段。
   目前 `Cargo.toml` 中的版本号仍为 `"2.2.0"`。
3. **重复升级的逻辑闭环**：
   后端在检测更新时，将本地版本 `2.2.0`（来自 `Cargo.toml`）与 GitHub 的最新 Release 版本 `2.3.0` 进行对比。检测到最新版本大于本地版本后，认为需要升级，从而触发升级弹窗。用户即使升级并重启，运行的依然是编译期版本号为 `2.2.0` 的包，导致一直陷入重复升级的循环。

## 解决方案
为保证版本号来源的一致性并防止未来版本同步遗漏，采取以下修复措施：
1. **修改后端版本获取逻辑**：
   将 `check_for_update_cmd` 改为接收 `tauri::AppHandle` 参数，并在运行时通过 `app.package_info().version.to_string()` 动态获取版本号。该版本号与前端的 `getVersion()` 一致，都是从应用配置中读取的，消除了对 `Cargo.toml` 编译期版本号的硬编码依赖。
2. **同步 Cargo.toml 版本号**：
   将 [Cargo.toml](file:///Users/swizard/code/agent-model-manager/src-tauri/Cargo.toml) 中的版本号同步修改为 `"2.3.0"`，保持项目配置的一致性。
