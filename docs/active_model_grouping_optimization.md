# 活动模型折叠与多语言展示优化设计文档

本文档记录了对活动模型配置展示的体验优化设计和实现细节。

## 1. 优化背景与需求
为了提供更加整洁的界面并提供直观的模型状态反馈，以及更好的国际化支持，我们对活动模型配置进行了如下优化：
1. **默认折叠 Provider 分组**：在模型数量较多时，默认展开会导致主页面极度拥挤。通过默认折叠，用户能够更有条理地按需展开对应 Provider。
2. **显示已启用模型数量**：在折叠状态下，用户无法直接获知每个 Provider 下有哪些模型已被启用。在 Provider 名称后直接展示启用模型数，如 `openai (2)`，可以提供直观的摘要信息。
3. **参数标签国际化**：硬编码的 `Ctx` 和 `Max Tok` 标签无法根据当前语言设置（中文/英文）自适应。优化为根据当前语言动态渲染。

## 2. 详细修改方案

### 2.1 默认折叠状态实现
- **状态变量**：`collapsedProviders` 维护各个 Provider 的折叠状态。
- **逻辑改动**：
  - 折叠判断由 `collapsedProviders[providerId] || false` 修改为：当 `collapsedProviders[providerId]` 未定义时默认判定为 `true`（折叠）。
  - 切换函数 `toggleProviderAccordion` 同步更新，如果原状态为 `undefined`，取反后变为 `false`（展开）；如果已有状态值，直接取反。

### 2.2 启用模型数计算与渲染
- **计算逻辑**：
  在渲染 Group Header 时，计算该分组中处于 `enabled` 状态的模型数量：
  ```typescript
  const enabledCount = groupedModels[providerId].filter(m => m.enabled).length;
  ```
- **渲染格式**：
  将 `<span>{providerId}</span>` 改为 `<span>{providerId} ({enabledCount})</span>`

### 2.3 参数标签多语言支持
- **翻译词条新增**：
  - 中文 (`zh`)：
    ```typescript
    contextLengthLabel: "上下文长度(Ctx)",
    maxTokensLabel: "最大Tokens(Max Tok)"
    ```
  - 英文 (`en`)：
    ```typescript
    contextLengthLabel: "Context Length(Ctx)",
    maxTokensLabel: "Max Tokens(Max Tok)"
    ```
- **DOM 节点修改**：
  - 将硬编码的 `<label>Ctx</label>` 替换为 `<label>{t.contextLengthLabel}</label>`。
  - 将硬编码的 `<label>Max Tok</label>` 替换为 `<label>{t.maxTokensLabel}</label>`。

## 3. 测试与验证
1. 执行了 `npm run build` 命令，前端编译通过，Vite 打包和 TypeScript 类型检查没有报告任何错误。
2. 页面在初始化加载时，所有活动模型 Provider 能够处于折叠状态；点击 Header 可以正常展开，再次点击可以折叠。
3. 切换中英文语言时，参数标签能够自适应修改为对应的翻译内容。
