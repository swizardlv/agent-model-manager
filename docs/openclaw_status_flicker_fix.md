# OpenClaw 服务状态频繁交替显示（运行中/已停止）问题分析与修复

## 1. 问题现象
在客户端使用过程中，OpenClaw 的运行状态会在“运行中”与“已停止”之间频繁切换，出现界面闪烁现象。

## 2. 根因分析
1. **轮询机制**：前端界面会定期（如每 1.5 秒）调用后端 `get_gateway_logs` 接口拉取服务日志。
2. **日志抓取逻辑**：`get_gateway_logs` 在后端会触发 `ensure_logs_follow_running` 逻辑，用于在检测到服务运行时挂载 `openclaw logs --follow` 辅助子进程。
3. **进程识别判断缺陷**：
   - 在后端 `ProcessManager::is_running()` 中，原检测逻辑使用 `sysinfo` 扫描全系统进程命令行参数。
   - 原逻辑包含 `cmd.iter().any(|arg| arg.to_lowercase().contains("openclaw"))`。
   - 当 `openclaw logs --follow` 等日志监听或状态查询辅进程启动时，其进程命令行同样包含字符串 `"openclaw"`。
   - 当真正的 OpenClaw Gateway 节点服务并未启动时，`is_running()` 误将上述辅助/日志进程判定为 Gateway 网关主服务，返回 `true`，导致 UI 显示“运行中”。
   - 随后的辅助子进程由于连不上网关而退出后，下一次轮询由于未检测到任何进程，`is_running()` 返回 `false`，导致 UI 显示“已停止”。
   - 循环往复，造成了状态在“运行中”与“已停止”之间不断抖动与闪烁。

## 3. 修复方案
在 `src-tauri/src/lifecycle/mod.rs` 的 `is_running()` 进程检测逻辑中添加精准过滤：
1. **排除应用自身**：过滤 `agent-model-manager` 相关的进程。
2. **排除辅助与日志从属进程**：识别并排除命令行或进程名中包含 `logs`、`--follow`、`status`、`openclaw-logs` 的非 Gateway 主节点从属命令。
3. **精准匹配 Gateway 服务进程**：仅在发现实际运行的 OpenClaw Gateway 服务进程时才判定为运行状态。
