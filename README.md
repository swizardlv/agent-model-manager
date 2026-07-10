<p align="center">
  <img src="assets/logo.svg" width="128" height="128" alt="Agent Model Manager Logo">
</p>

<h1 align="center">Agent Model Manager</h1>

<p align="center">
  <strong>The Ultimate Control Console for Multi-Model Gateways & Agent Routers</strong>
</p>

<p align="center">
  <a href="README_zh.md">切换至中文版 (Chinese Version)</a>
</p>

---

**Agent Model Manager** is a visual orchestrator designed to streamline how you configure, test, and manage LLM endpoints for agent routing gateways. We bridge the gap between complex developer configurations and seamless multi-model execution, providing native support for OpenClaw and future extendability for Hermes and Pi.

## 🚀 Resolving Your Agent Pain Points

If you work with autonomous agents, you know how fragile the configuration layer can be. Agent Model Manager is built specifically to address these everyday developer pain points:

* **Pain Point 1: Fragile Config Files & Syntax Headaches**
  * *The Problem*: Modifying complex JSON or YAML gateway configurations manually is error-prone. A single missing comma can crash your gateway.
  * *Our Solution*: A fully visual, sleek workspace. Edit APIs, customize base URLs, and toggle models with single clicks. Configurations are saved using clean metadata schemas, keeping raw configs tidy and valid.
* **Pain Point 2: Blind API Testing & Wasted Tokens**
  * *The Problem*: Verifying if an API key is valid or testing network latency usually requires running manual chat commands or script triggers, wasting tokens and time.
  * *Our Solution*: A built-in, zero-token latency testing system. Measure connection speeds, verify endpoints, and get real-time health checks on your model pool without consuming model output quotas.
* **Pain Point 3: Lack of Failover & High Availability**
  * *The Problem*: When a primary model API fails during an autonomous run, the entire agent run crashes.
  * *Our Solution*: Manage primary models and fallback queues visually. Set up backup paths so your gateway automatically redirects traffic to a healthy alternative if your primary endpoint goes down.
* **Pain Point 4: Out-of-Sync Downstream Clients**
  * *The Problem*: Modifying models in the gateway doesn't always reflect in client catalogs, leaving ghost models in downstream UI dropdowns.
  * *Our Solution*: Automatic catalog cache synchronization. Whenever you edit, enable, or disable models, the manager updates the physical plugin catalog dynamically, preventing outdated mock data from polluting your workflow.

---

## 🎨 3D Interactive Showroom (Brand Identity)

Our new logo is inspired by **Cooperative Neurons** (Node Network), representing dynamic neural links, agent pipelines, and high-performance routing.

To see our brand identity presentation, double-click and open the offline interactive showroom:
👉 **[logo_showcase.html](file:///Users/swizard/.gemini/antigravity-cli/brain/fe9c6c3a-6b99-4591-9bad-821085bf923c/logo_showcase.html)**

This page renders 4 high-end background simulations using real-time CSS shaders and 3D parallax tilt effects (Frosted Titanium, Fluid Abyss purple-orange, LED Matrix retro-futurism, and Glassmorphism UI Container). Move your mouse over the cards to experience live lighting interactions.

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
