<p align="center">
  <img src="assets/logo.svg" width="128" height="128" alt="Agent Model Manager Logo">
</p>

<h1 align="center">Agent Model Manager</h1>

<p align="center">
  <strong>The Visual Control Console for Multi-Model Gateways & Agent Routers</strong>
</p>

<p align="center">
  <a href="README_zh.md">切换至中文版 (Chinese Version)</a>
</p>

---

**Agent Model Manager** is a visual control panel designed to manage, test, and orchestrate LLM endpoints for agent routing gateways. Instead of struggling with cold configuration lines, it gives you a real-time command center to govern model availability, health checks, and fallback policies.

---

## 🧭 Interface Overview (How it works)

To give you an instant understanding of the application layout and features, here is the functional layout map of the control console:

```text
+--------------------------------------------------------------------------------+
|  [Logo] Agent Model Manager v2.2.0                    [Start] [Stop] [Hot-Restart] |
+--------------------------------------------------------------------------------+
|  [Agent Frameworks:  ● OpenClaw  |  ○ Hermes  |  ○ Pi ]      Status: RUNNING    |
+--------------------------------------------------------------------------------+
|                                       |                                        |
|  LEFT PANEL: ACTIVE MODELS CONTROL    |  RIGHT PANEL: ROUTING & DIAGNOSTICS    |
|                                       |                                        |
|  [+] Add Model (Official/Custom)      |  1. Routing Orchestration              |
|  -----------------------------------  |     - Default Route Model: [Select ▼]  |
|  ▼ Google Gemini (2 active)           |     - Fallback Chain:                  |
|    [API Key: *******]  [Sync Pull]    |       [Model A] -> [Model B] -> [C]    |
|    [x] gemini-2.5-pro    (Ctx/MaxTok) |                                        |
|    [x] gemini-2.5-flash  (Ctx/MaxTok) |  2. Connection Diagnostics Hub         |
|                                       |     - [Test Connection] (Zero-Token)   |
|  ▼ MiniMax (All Disabled -> Off)      |     - gemini-2.5-pro   ........  85ms  |
|    [ ] minimax-m2.7                   |     - minimax-m2.7     ........  Offline|
|                                       |                                        |
|  ▼ Custom Provider (http://v1/models) |  3. Real-time Gateway Log Terminal     |
|    [x] deepseek-r1                    |     [gateway] Reloading configurations |
|                                       |     [gateway] Route request to Gemini  |
+--------------------------------------------------------------------------------+
```

---

## 🎯 Product Value & Real-world Scenarios

Here is how Agent Model Manager solves the critical headaches of managing LLMs for agent workflows:

### 1. Ditch Manual Configuration Errors
* **The Value**: Hand-editing fragile YAML/JSON configuration files is slow and dangerous.
* **How it helps**: 
  * The **Left Panel** lists all providers in clean accordion groups.
  * Update API keys, endpoints, or toggle model active states visually.
  * When saved, the backend handles file rewriting safely, ensuring schemas are always valid and syntactically correct.

### 2. Zero-Token Latency Diagnostics
* **The Value**: Verifying if an API key is active or testing backend response times shouldn't cost you model tokens or require coding test scripts.
* **How it helps**: 
  * Click the **Test Connection** button on the **Right Panel**.
  * The system fires ultra-lightweight probes to measure network round-trip latency (in milliseconds).
  * Check the logs in the built-in terminal at the bottom to verify routing handshakes instantly.

### 3. Visual Failover & Fallback Orchestration
* **The Value**: When a primary LLM (e.g., GPT-4) hits rate limits or goes offline, your autonomous agent workflow crashes.
* **How it helps**: 
  * Select your **Default Route Model** in the visual dropdown.
  * Order your **Fallback Chain** horizontally. If the default model fails, the gateway immediately redirects requests to backup endpoints without interrupting the agent.

### 4. Perfect Downstream Clean-up (No residue)
* **The Value**: Disabling a provider in configs often leaves "ghost models" in downstream client dropdown menus due to cache fallbacks.
* **How it helps**:
  * If you disable all models under a provider (like `minimax`), the manager dynamically sets the physical plugin enabled state in `openclaw.json` to `false` and flushes the catalog cache. 
  * Downstream clients read a clean environment with zero residual inactive models.

---

## 🛠️ Developer Setup & TDD

This project is built under strict Test-Driven Development (TDD) guidelines:

```bash
# 1. Run Backend Rust Tests
cd src-tauri
cargo test

# 2. Spin Up Frontend Dev Server
cd ..
npm install
npm run tauri dev
```

## 📦 Automated Release Pipeline

We utilize GitHub Actions to build separate, optimized native bundles for different architectures, preventing bloated universal binaries:
* **macOS (Apple Silicon)**: Native `.dmg` for ARM64 (`aarch64-apple-darwin`)
* **macOS (Intel)**: Native `.dmg` for x86_64 (`x86_64-apple-darwin`)
* **Windows**: Native `.msi` (`x86_64-pc-windows-msvc`)
* **Linux**: Native `.deb` and `.AppImage`
