# Agent Model Manager 开发交接文档 (HANDOFF)

本文档总结了当前阶段对 **Agent Model Manager** 的核心功能重构、Bug 修复细节以及目前的代码编译与测试状态，以便下一任 AI 或开发人员能够无缝接手后续开发工作。

---

## 1. 核心工作总结 (Work Accomplished)

### 1.1 官方渠道与订阅大合并重构
* **需求背景**：官方渠道和订阅功能本质是同一个东西。用户在导入模型时应减少不必要的步骤（Base URL 输入与网络拉取），并允许快速选择或自由补充输入。
* **重构逻辑**：
  * **Unified Modal 重组**：移除了原有的“订阅链接导入 (Tab 3)”，仅保留了「**官方渠道导入** (Tab 1)」和「**自定义 Endpoint** (Tab 2)」。
  * **零配置内置加载**：在官方导入 Tab 中，选中 Provider 后立刻加载内置的推荐官方模型列表以供多选（隐藏了 Base URL 输入框与动态拉取的同步步骤），一键确认时将 `baseUrl` 置空，使其走 openclaw 原生路由。
  * **手动输入更多模型 ID**：在 Tab 1 和 Tab 2 勾选列表上方均新增了 `手动输入更多模型 ID (选填，支持逗号或换行分隔)` 的文本域。提交流程会将**勾选的模型与手填的模型进行合并去重**后再存盘，赋予了用户无限的扩展自由度。

### 1.2 快捷「编辑 Provider」与「懒加载拉取」统一弹窗
* **需求背景**：原本直接在主面板卡片内部放置的密码更换框显得杂乱且操作繁琐，需要将 Provider 修改 Key/Base URL 与同步模型的能力高度收拢。
* **重构逻辑**：
  * **清除杂乱 UI**：移除了卡片内部的就地 Key 编辑输入框，在 Accordion 分组标题右侧增设了优雅的 [「编辑」](file:///src/App.tsx) 图标按钮。
  * **Unified Edit Modal**：点击编辑图标唤起专用弹窗，该弹窗同时集成了 API Key 修改、Base URL 修改和拉取更新模型三大功能。
  * **懒加载模型列表**：默认不强制在弹窗打开时执行网络拉取。弹窗内含「连接并拉取最新模型列表」按钮。用户若只想改 Key/URL，直接修改后点击保存即可；若想同步模型，点按钮拉取到列表后才会展开多选框和手填区，分流合理，交互流畅。

### 1.3 API Key 默认值智能提取与回显
* **Bug 修复**：用户在使用 NVIDIA 等依赖系统环境（如 `NVIDIA_API_KEY`）授权 of Provider 进行快捷拉取和导入时，弹窗中的 API Key 往往为空，导致点击“确认更新”时会触发 HTML5 表单的 `required`（必填）拦截，严重阻碍体验。
* **自愈方案**：
  * **后端增加默认 Key 查询命令**：在 [src-tauri/src/lib.rs](file:///src-tauri/src/lib.rs) 中新增了 `get_provider_default_key_cmd` Tauri 命令，可以识别常见的官方 Provider，并读取系统环境变量（如 `NVIDIA_API_KEY`、`OPENAI_API_KEY`、`MINIMAX_API_KEY` 等）。同时增加物理文件解析自愈与同步写入逻辑：当系统运行环境变量缺失时，系统会优先寻找并解析 OpenClaw 各官方插件的配置文件（如 `~/.openclaw/agents/main/agent/plugins/<provider>/catalog.json` 中的 `apiKey`），若没读到，则降级继续解析官方独立的凭据文件（包括：Gemini `~/.gemini/oauth_creds.json` 中的 `access_token`；MiniMax 官方的 `~/.minimax/oauth_creds.json` 中的 `access_token` 及其 Agent Mavis 本地配置 `~/.mavis/config.yaml` 中的 `provider.minimax.options.apiKey`；OpenAI `~/.codex/auth.json` 中的 `tokens.access_token`；Claude `~/.claude/.credentials.json` 中的 `claudeAiOauth.accessToken`），并且以工作区 `.env` 与 `~/.openclaw/.env` 物理文件作为 fallback 兜底。若提取成功，系统会将其还原并注入当前运行进程的环境变量中。**为了保证密钥修改的同步性，在调用 `save_config` 时，如果检测到用户修改了 provider 的 `apiKey`，系统会在保存 `openclaw.json` 后，同步修改该 provider 在各官方插件目录中的 `catalog.json` 物理文件**，实现密钥的完整同步与自愈。
  * **前端自动填充与回显**：不管是初次打开“新增模型”弹窗，还是打开“编辑 Provider”弹窗，如果检测到 `openclaw.json` 里未显式保存对应 Provider 的 Key，前端会**异步拉取系统环境变量中的 Key 预填进输入框并密码掩码显示**。用户不需要重复查找和填写，直接点击“确认保存”即可通过校验并完成更新。

### 1.4 其他已解决的核心技术痛点
* **物理路径物理自愈**：后端改用 `Path::exists()` 物理校验替代原本 spawn -h 的方式，彻底解决了 node nvm 环境下执行报错导致路径验证总是显示警告的 Bug。
* **shebang npm 脚本包装**：对 openclaw CLI 的 lifecycle 托管命令（start/stop/restart）均采用 `sh -c` (macOS/Linux) 或 `cmd /C` (Windows) 进行外层 Shell 包装，避免了 shebang cli 脚本在 Tauri 裸进程下无法直接 spawn 启动网关服务的问题。
* **Node.js 进程检测精准匹配**：用 sysinfo 扫描进程 cmd 命令参数列表是否包含 `"openclaw"`，精确判定 openclaw 服务存活状态，杜绝误判与日志重连死锁。
* **候选模型模糊筛选 (Filter)**：在官方、自定义以及编辑拉取的三个模型候选框上方，均增加了 `🔍 关键字过滤筛选` 输入框。并且「全选」与「取消全选」自适应地**只对过滤后可见的模型生效**，在海量候选模型中体验绝佳。

### 1.5 活动模型配置展示逻辑优化
* **默认折叠 Provider 分组**：通过修改 `isCollapsed` 折叠状态变量与 `toggleProviderAccordion`，将活动模型配置中各个 Provider 分组的默认折叠状态设置为折叠（合上去）状态，优化界面复杂度。
* **已启用模型数直观展示**：在 Group Header 中实时计算并渲染处于 `enabled` 状态的模型数量，采用 `{providerId} ({enabledCount})` 格式进行友好展示。
* **模型参数标签多语言支持**：国际化语言包新增 `contextLengthLabel` ("上下文长度(Ctx)") 与 `maxTokensLabel` ("最大Tokens(Max Tok)")，并将模型卡片参数行原本硬编码的标签更新为多语言自适应。

---

## 2. 目前代码与测试状态 (Build & Tests)

* **前端打包状况**：
  * 执行 `npm run build` 无任何 TypeScript 报错与隐式 any (TS7006) 错误，打包 100% 成功。
  * `ts && vite build` 完美通过。
* **后端测试状况**：
  * 执行 `cargo test` 7个核心测试用例全数通过（全绿灯），无任何编译警告。
  * 涵盖：系统进程检测、CRUD 新增/删除模型、内置 providers 列表解析以及 lifecycle Mock 测试。

---

## 3. 已知文件目录结构与关键引用 (Files of Interest)

1. [src/App.tsx](file:///Users/swizard/code/agent-model-manager/src/App.tsx)
   * 前端主业务组件。负责所有状态控制、Unified Modal、Edit Provider 弹窗与 API Key 环境变量同步（`useEffect` 在 333 行附近）。
2. [src-tauri/src/lib.rs](file:///Users/swizard/code/agent-model-manager/src-tauri/src/lib.rs)
   * 后端命令绑定入口。包含 `get_provider_default_key_cmd`（123行左右）、`fetch_custom_endpoint_cmd` 升级鉴权以及 `validate_binary_path_cmd` 物理检验。
3. [src-tauri/src/scraper/mod.rs](file:///Users/swizard/code/agent-model-manager/src-tauri/src/scraper/mod.rs)
   * 内置模型刮削与自定义 Endpoint 拉取逻辑。包含已升级的 API Key Bearer 鉴权拉取逻辑。
4. [src-tauri/src/lifecycle/mod.rs](file:///Users/swizard/code/agent-model-manager/src-tauri/src/lifecycle/mod.rs)
   * 系统托管的 openclaw 守护进程生命周期控制逻辑。

---

## 4. 下一步开发指引 (Next Steps)

若需要继续改进或扩展项目，可以从以下几个方向着手：
1. **支持更多官方环境凭证读取**：可以在 [lib.rs](file:///src-tauri/src/lib.rs) 中的 `get_provider_default_key_cmd` 函数里追加更多的官方云平台 API Key 环境变量名，增强回显面。
2. **连接性与延迟测试 (Latency Check)**：模型卡片右侧内置了点击卡片或列表时动态测算端点延迟（Ping）的 badge，可以进一步针对这部分在 `ScraperManager::validate_connectivity` 中的响应与超时机制进行微调和健壮性设计。
3. **元数据持久化增强**：可以对 `model_manager_metadata.json`（已禁用的模型与自定义 openclaw 物理路径）做进一步的配置审计和历史备份。
