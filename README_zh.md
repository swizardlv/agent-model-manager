<p align="center">
  <img src="assets/logo.svg" width="128" height="128" alt="Agent Model Manager Logo">
</p>

<h1 align="center">Agent Model Manager</h1>

<p align="center">
  <strong>面向多模型网关与 Agent 路由器的终极图形化控制台</strong>
</p>

<p align="center">
  <a href="README.md">English Version / 英文版</a>
</p>

---

**Agent Model Manager** 是一款专为大模型智能代理网关量身打造的可视化编排管理器。我们致力于消弥底层繁琐开发配置与上层多模型运行之间的鸿沟，提供开箱即用的 OpenClaw 原生支持，并具备针对 Hermes 与 Pi 等未来多 Agent 生态的卓越扩展性。

## 🚀 直击您在 Agent 使用中的核心痛点

如果您在日常开发或生产中运行自主 Agent（智能代理），您一定深知其模型配置层的繁琐与易碎。本管理器专门为了解决开发者在模型管理中的以下痛点而设计：

* **痛点一：手动修改配置文件繁杂，极易出错**
  * *问题*：手动在终端里编辑成百上千行的 JSON 或 YAML 网关配置极易引入语法错误，缺少一个逗号就会导致整个网关崩溃重启失败。
  * *我们的解决方案*：全可视化的现代化磨砂工作台。API 密钥、自定义 Base URL 以及模型列表均可一键修改、开关。配置采用精简的侧载 Metadata 机制保存，保持原始网关配置的纯净与安全。
* **痛点二：API 验证全凭盲盒，测试损耗 Token**
  * *问题*：想要确认某个模型密钥是否有效、网络延时如何，通常只能写测试脚本或运行实际对话命令，既浪费 Token，又效率低下。
  * *我们的解决方案*：内置零 Token 损耗的一键延迟探测测试系统。通过极轻量的无损探测快速测量与各模型节点的连通耗时，健康状态一目了然。
* **痛点三：模型 API 频繁波动，缺乏自动故障降级**
  * *问题*：自主 Agent 在执行长流程任务时，一旦主模型 API 突然限制或连接超时，整个 Agent 任务链就会彻底崩溃中断。
  * *我们的解决方案*：图形化编排主模型与后备 Fallback 模型队列。为主通道设定优先级 backup 路径，在主模型故障时网关自动重定向，实现 Agent 业务层自愈。
* **痛点四：下游客户端配置不同步，ghost 模型残留**
  * *问题*：在网关禁用了某些模型后，下游客户端的 UI 下拉框或列表中仍然能看到它们，无法干净利落地剔除。
  * *我们的解决方案*：底层目录物理同步。无论是添加、删除模型还是切换启用状态，管理器都会在保存时强制将最新可用列表写回对应的插件 catalog.json 物理缓存，并在无活跃模型时动态关闭物理插件开关（彻底防止 minimax 等空 Overlay 的网关 fallback 缺陷），确保下游呈现绝对干净。

---

## 🎨 3D 互动展厅 (品牌视觉)

我们全新的 Logo 设计灵感来源于 **协同神经元 (Cooperative Neurons — Node Network)**，代表着 Agent 之间的无缝协同、智能流转和高效路由。

我们为您准备了高阶的 3D Parallax 实时光影交互展厅。您可以通过以下链接在本地浏览器直接打开把玩：
👉 **[logo_showcase.html](file:///Users/swizard/.gemini/antigravity-cli/brain/fe9c6c3a-6b99-4591-9bad-821085bf923c/logo_showcase.html)**

网页使用原生 CSS Shaders 精准模拟了钛灰磨砂金属（Frosted）、流体紫蓝极光（Fluid）、数字 CRT 点阵（LED）和半透玻璃拟物（UI Container）4 大高端物理展示卡牌。将鼠标移入卡片即可体验实时 3D 倾斜与反光映射效果！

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
