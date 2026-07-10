<p align="center">
  <img src="assets/logo.svg" width="128" height="128" alt="Agent Model Manager Logo">
</p>

<h1 align="center">Agent Model Manager</h1>

<p align="center">
  <strong>面向多模型网关与 Agent 路由器的图形化控制台</strong>
</p>

<p align="center">
  <a href="README.md">English Version / 英文版</a>
</p>

---

**Agent Model Manager** 是一款专为智能代理路由网关设计的可视化控制台。它摒弃了冰冷繁琐的配置文件编辑，为开发者提供了一个集模型状态管理、网络连通性探测、主备通道编排和网关进程日志于一体的实时指挥中心。

<p align="center">
  <img src="assets/screenshot.png" width="800" alt="Agent Model Manager 界面截图" style="border-radius: 8px; box-shadow: 0 20px 50px rgba(0,0,0,0.35);">
</p>

---

## 🎯 核心价值与典型应用场景

在开发或生产中配置 Agent 路由时，本管理器能为您解决以下痛点问题：

### 1. 告别脆弱的手动配置，防止格式错误
* **核心价值**：手动在终端里修改 JSON/YAML 配置文件极易因为缺失逗号或括号导致网关服务崩溃。
* **场景应用**：
  * 在 **左侧面板** 中，所有官方和自定义的 Model Provider 都按折叠卡片分组整齐排列。
  * 可视化填写 API 密钥、配置端点，或一键勾选启用/禁用模型，调整 `Ctx` (上下文长度) 等参数。
  * 保存时由 Rust 后端自动执行文件写入与格式化，确保网关配置文件永远语法正确。

### 2. 零 Token 消耗探测，秒级连通性诊断
* **核心价值**：测试密钥是否有效、网络延时如何，不应该通过跑聊天测试来消耗昂贵的 Token。
* **场景应用**：
  * 在 **右侧面板** 诊断区，点击 **探测延迟** 按钮。
  * 系统会向各模型 API 发送超轻量级探测握手包，在列表中以毫秒 (ms) 为单位实时渲染网络延迟。
  * 配合底部的 **实时日志终端**，直观观察网关底层的路由重载和握手过程。

### 3. 主备模型链编排，规避 Agent 崩溃中断
* **核心价值**：在长流程任务中，若主模型 API 限制或网络波动，整个 Agent 运行就会彻底中断。
* **场景应用**：
  * 在右侧的 **路由编排区** 选择您的 **默认路由模型**。
  * 拖拽式或列表化定制您的 **备用降级链路**。当主模型发生波动时，路由网关会自动把请求无缝降级至备选模型，保证 Agent 业务不停机。

### 4. 彻底同步，无 ghost 模型残留
* **核心价值**：在网关层面关闭某些模型后，下游客户端下拉栏里常常残留已被废弃的 ghost 模型。
* **场景应用**：
  * 当您在左侧完全关闭某个 Provider 底下的全部模型时，管理器会在保存时联动修改 `openclaw.json` 中的 `plugins.entries`，物理关闭该插件，并清空其 catalog 缓存。
  * 下游客户端重新获取模型列表时，能够得到绝对干净的可用环境。

---

## 🛠️ 项目构建与测试 (TDD)

本项目严格贯彻测试驱动开发（TDD）理念：

```bash
# 1. 运行 Rust 后端单元测试
cd src-tauri
cargo test

# 2. 启动本地开发热更新环境
cd ..
npm install
npm run tauri dev
```

## 📦 自动化发布流水线 (CI/CD)

我们使用 GitHub Actions 为不同的操作系统及芯片架构提供独立的并发编译，规避臃肿的合包：
* **macOS (Apple Silicon 芯片)**：原生 `.dmg` (ARM64 架构)
* **macOS (Intel 芯片)**：原生 `.dmg` (x86_64 架构)
* **Windows**：原生 `.msi` 安装包
* **Linux**：`.deb` 及 `.AppImage` 生产包

## ⚠️ macOS 安全提示（应用提示“已损坏，无法打开”）

由于本应用没有使用苹果官方付费的开发者证书进行签名和公证，从浏览器下载安装后，macOS Gatekeeper 可能会拦截启动，并误报 **“应用已损坏，无法打开”**。

若要解决此问题并正常运行应用，请打开终端执行以下命令（解除安全隔离）：

```bash
sudo /usr/bin/xattr -r -d com.apple.quarantine "/Applications/Agent Model Manager.app"
```
