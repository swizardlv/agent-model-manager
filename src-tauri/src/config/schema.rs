use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
pub struct GlobalMetadata {
    #[serde(default)]
    pub active_agent: Option<String>,
    #[serde(default)]
    pub custom_binary_path: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
pub struct GatewayConfig {
    #[serde(default)]
    pub mode: Option<String>,
    #[serde(default)]
    pub port: Option<u16>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
pub struct OpenClawConfig {
    #[serde(rename = "$schema", skip_serializing_if = "Option::is_none")]
    pub schema: Option<String>,
    
    #[serde(default)]
    pub gateway: Option<GatewayConfig>,
    
    #[serde(default)]
    pub agents: AgentsConfig,
    
    #[serde(default)]
    pub models: ModelsConfig,
    
    #[serde(flatten, default)]
    pub extra: HashMap<String, serde_json::Value>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
pub struct AgentsConfig {
    #[serde(default)]
    pub defaults: AgentDefaults,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
pub struct AgentDefaults {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workspace: Option<String>,
    #[serde(default)]
    pub model: ModelSelection,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
pub struct ModelSelection {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fallbacks: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
pub struct ModelsConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    #[serde(default)]
    pub providers: HashMap<String, ProviderConfig>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
pub struct ModelConfigObject {
    pub id: String,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,

    #[serde(rename = "contextWindow", skip_serializing_if = "Option::is_none")]
    pub context_window: Option<i64>,

    #[serde(rename = "maxTokens", skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<i64>,
    
    #[serde(flatten, default)]
    pub extra: HashMap<String, serde_json::Value>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
pub struct ProviderConfig {
    #[serde(rename = "apiKey", skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,
    
    #[serde(rename = "baseUrl", skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,
    
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api: Option<String>,
    
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub models: Vec<ModelConfigObject>,
    
    #[serde(flatten, default)]
    pub extra: HashMap<String, serde_json::Value>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
pub struct ModelConfigBackup {
    #[serde(rename = "providerId")]
    pub provider_id: String,
    pub model: ModelConfigObject,
}

/// 侧载的配置管理元数据（避免污染 openclaw.json 的 schema）
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
pub struct ManagerMetadata {
    /// 禁用的模型列表，格式为 "provider/model_id"
    #[serde(default)]
    pub disabled_models: Vec<String>,
    
    /// 禁用的 Provider 列表，格式为 "provider_id"
    #[serde(default)]
    pub disabled_providers: Vec<String>,

    /// 当前管理的 Agent，"openclaw" 或 "hermes"
    #[serde(default)]
    pub active_agent: Option<String>,

    /// 用户指定的自定义 openclaw 二进制执行路径
    #[serde(default)]
    pub custom_binary_path: Option<String>,

    /// 备份的被禁用模型配置
    #[serde(default)]
    pub disabled_model_configs: Vec<ModelConfigBackup>,

    /// 备份的被禁用 Provider 自身配置
    #[serde(default)]
    pub disabled_provider_configs: std::collections::HashMap<String, ProviderConfig>,

    /// Hermes 用户自定义新增的非内置模型（按 provider/model 格式存储）
    #[serde(default)]
    pub extra_hermes_models: Vec<ModelConfigBackup>,

    /// Hermes 用户自定义 Provider 的配置（apiKey/baseUrl 等），key 为 provider_id
    /// 仅用于完全自定义的非内置 Provider（不在内置列表和 other_known 列表中）
    #[serde(default)]
    pub custom_hermes_providers: std::collections::HashMap<String, ProviderConfig>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct HermesConfigYaml {
    #[serde(default)]
    pub model: Option<HermesModelConfig>,
    #[serde(default)]
    pub auxiliary: Option<std::collections::HashMap<String, serde_json::Value>>,
    #[serde(flatten, default)]
    pub extra: std::collections::HashMap<String, serde_json::Value>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct HermesModelConfig {
    #[serde(default)]
    pub provider: Option<String>,
    #[serde(default, rename = "default")]
    pub default_model: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub base_url: Option<String>,
    #[serde(default)]
    pub api_mode: Option<String>,
}
