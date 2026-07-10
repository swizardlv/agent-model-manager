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

<p align="center">
  <img src="assets/screenshot.png" width="800" alt="Agent Model Manager Dashboard Screenshot" style="border-radius: 8px; box-shadow: 0 20px 50px rgba(0,0,0,0.35);">
</p>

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
* **The Value**: Verifying if an API key is active or testing network round-trip delay shouldn't cost you model tokens or require coding test scripts.
* **How it helps**: 
  * Click the **Test Connection** button on the **Right Panel**.
  * The system fires ultra-lightweight probes to measure network response speed (in milliseconds).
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

## ⚠️ macOS Gatekeeper Warning (App "Damaged" Error)

Since this application is not signed with an official paid Apple Developer Certificate, macOS Gatekeeper may block it upon first install, displaying an error stating that **"the app is damaged and cannot be opened"**.

To resolve this and run the application, open your terminal and run:

```bash
sudo /usr/bin/xattr -r -d com.apple.quarantine "/Applications/Agent Model Manager.app"
```
