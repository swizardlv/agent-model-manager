# Agent 切换器集成与同步设计文档

本文档记录了在前端 `src/App.tsx` 中集成 Agent 切换器的详细设计、实现与状态同步逻辑。

## 1. 背景与需求

本管理器目前需要支持多 Agent 配置。为了允许用户在 `OpenClaw` 和 `Hermes` 两个 Agent 之间便捷切换，需要在前端主界面上实现一个精美的切换器，并使切换后的状态与 Rust 后端实时同步，加载对应 Agent 的配置文件。

## 2. 界面设计

为保持整体的高级感与磨砂玻璃（Glassmorphism）视觉风格，设计了以下细节：
- **位置**：置于顶部 Header 的 `brand-section` 右侧，使标题和切换器横向排列，不占用额外的页面高度，视觉结构更加紧凑。
- **外观**：采用 Segmented Control（分段选择器）样式：
  - 容器使用磨砂玻璃背景色（`rgba(255, 255, 255, 0.02)` / `rgba(0, 0, 0, 0.03)`），并配置了高斯模糊效果（`blur(12px)`）以及微弱的边框和内阴影。
  - 活动项按钮根据当前 Agent 赋予不同的渐变背景：OpenClaw 激活时显示淡紫色渐变背景和紫色细边框，Hermes 激活时显示淡青色渐变背景和青色细边框。
  - 激活项辅以发光文本投影（`textShadow`）及淡雅的外阴影，带来流畅的视觉效果。
  - 全面适配夜间（Dark）与白昼（Light）主题，通过读取 `theme` 变量动态调整容器背景、阴影和按钮边框。

## 3. 实现细节

### 3.1 前端元数据结构更新
在 TypeScript 中，`ManagerMetadata` 增加了可选的 `active_agent` 字段，以适配 Rust 后端返回的元数据结构：
```typescript
interface ManagerMetadata {
  disabled_models: string[];
  disabled_providers: string[];
  active_agent?: string; // 新增字段
  custom_binary_path?: string;
}
```

### 3.2 切换处理与状态同步
- **单向触发切换**：添加 `handleAgentSwitch` 异步方法。当用户点击切换时，向后端发送 Tauri 指令 `switch_agent_cmd`（传参形式为 `{ agentType: "openclaw" | "hermes" }`），随后调用本地状态设置并触发 `loadConfig()` 刷新。
- **双向自愈同步**：修改 `loadConfig` 方法。在向后端请求配置并获取到最新的 `ManagerMetadata` 后，判断后端当前 active 的 Agent，若存在则更新前端的 `currentAgent` 状态。这保证了即使后端因配置文件读取或命令行调用发生变化，前端界面也能同步对应 Agent 的最新状态。

### 3.3 放开 Hermes 界面限制
此前代码将所有非 `"openclaw"` 的 Agent 都在 Workspace 区拦截为“建设中”页面。在此次迭代中，Hermes 相关的配置已具备正常读写能力（对应 `~/.hermes/config.yaml` 和 `.env`），因此修改了 Workspace 拦截条件，仅在 `currentAgent === "pi"` 时显示建设中页面，从而向用户正式开放了对 Hermes 的模型及守护进程的可视化配置。

## 4. 验证与构建

已在终端执行编译打包验证：
```bash
npm run build
```
输出表明前端 TypeScript 类型检查和 Vite 打包均正常通过：
```
dist/index.html                   0.47 kB
dist/assets/index-Bav6i1a0.css   14.57 kB
dist/assets/index-D97PAHZe.js   238.62 kB
built in 894ms
```
无任何 TypeScript 或构建错误。
