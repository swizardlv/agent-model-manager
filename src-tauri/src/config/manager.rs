use std::path::{Path, PathBuf};
use std::fs;
use crate::config::schema::{OpenClawConfig, ManagerMetadata, ProviderConfig, ModelConfigObject};

pub struct ConfigManager {
    config_path: PathBuf,
    meta_path: PathBuf,
    pub config: OpenClawConfig,
    pub metadata: ManagerMetadata,
}

impl ConfigManager {
    /// 构造一个新的配置管理器
    pub fn new(config_path: PathBuf, meta_path: PathBuf) -> Self {
        Self {
            config_path,
            meta_path,
            config: OpenClawConfig::default(),
            metadata: ManagerMetadata::default(),
        }
    }
}

fn update_plugin_catalog(
    file_path: &Path,
    provider_id: &str,
    api_key: Option<&str>,
    base_url: Option<&str>,
    active_models: &[crate::config::schema::ModelConfigObject],
) -> Result<(), String> {
    if file_path.exists() {
        if let Ok(content) = fs::read_to_string(file_path) {
            if let Ok(mut val) = serde_json::from_str::<serde_json::Value>(&content) {
                if let Some(p) = val.get_mut("providers").and_then(|p| p.get_mut(provider_id)) {
                    // 1. 同步 api_key
                    if let Some(key) = api_key {
                        p["apiKey"] = serde_json::Value::String(key.to_string());
                    }
                    // 2. 同步 base_url
                    if let Some(url) = base_url {
                        p["baseUrl"] = serde_json::Value::String(url.to_string());
                    }
                    // 3. 同步 models 列表
                    if let Ok(models_val) = serde_json::to_value(active_models) {
                        p["models"] = models_val;
                    }
                    
                    if let Ok(new_content) = serde_json::to_string_pretty(&val) {
                        let _ = fs::write(file_path, new_content);
                    }
                }
            }
        }
    }
    Ok(())
}

fn set_plugin_enabled(
    extra: &mut std::collections::HashMap<String, serde_json::Value>,
    provider_id: &str,
    enabled: bool,
) {
    let lower_prov = provider_id.to_lowercase();
    let plugin_key = match lower_prov.as_str() {
        "minimax-cn" => "minimax",
        "gemini" => "google",
        _ => &lower_prov,
    };

    if let Some(plugins_val) = extra.get_mut("plugins") {
        if let Some(entries) = plugins_val.get_mut("entries") {
            if let Some(plugin_obj) = entries.get_mut(plugin_key) {
                if let Some(obj) = plugin_obj.as_object_mut() {
                    obj.insert("enabled".to_string(), serde_json::Value::Bool(enabled));
                }
            } else if let Some(entries_obj) = entries.as_object_mut() {
                let mut map = serde_json::Map::new();
                map.insert("enabled".to_string(), serde_json::Value::Bool(enabled));
                entries_obj.insert(plugin_key.to_string(), serde_json::Value::Object(map));
            }
        }
    }
}

fn is_bundled_provider(provider_id: &str) -> bool {
    let lower = provider_id.to_lowercase();
    matches!(
        lower.as_str(),
        "openai" | "anthropic" | "google" | "gemini" | "minimax" | "minimax-cn" | "deepseek" | "openrouter" | "groq" | "together" | "mistral" | "nvidia"
    )
}

impl ConfigManager {
    /// 清理非法的 "extra" 键值对，避免污染序列化输出导致配置校验失败
    fn clean_extra_fields(&mut self) {
        for provider in self.config.models.providers.values_mut() {
            for model in &mut provider.models {
                model.extra.remove("extra");
            }
        }
    }

    /// 在保存前，备份并从 openclaw.json 的活跃列表中剥离被禁用的模型
    fn backup_and_strip_disabled_models(&mut self) -> Vec<crate::config::schema::ModelConfigBackup> {
        let mut backups = Vec::new();
        let disabled_keys = self.metadata.disabled_models.clone();
        
        for key in disabled_keys {
            if let Some(pos) = key.find('/') {
                let provider_id = &key[..pos];
                let model_id = &key[pos + 1..];
                
                if let Some(provider) = self.config.models.providers.get_mut(provider_id) {
                    if let Some(model_pos) = provider.models.iter().position(|m| m.id == model_id) {
                        let removed_model = provider.models.remove(model_pos);
                        backups.push(crate::config::schema::ModelConfigBackup {
                            provider_id: provider_id.to_string(),
                            model: removed_model,
                        });
                    }
                }
            }
        }
        
        backups
    }

    /// 将备份的禁用模型重新还原拼回到内存配置中，以供前端展示与后续管理
    fn restore_disabled_models(&mut self, backups: &[crate::config::schema::ModelConfigBackup]) {
        for backup in backups {
            if let Some(provider) = self.config.models.providers.get_mut(&backup.provider_id) {
                let exists = provider.models.iter().any(|m| m.id == backup.model.id);
                if !exists {
                    provider.models.push(backup.model.clone());
                }
            }
        }
    }

    /// 在保存前，备份并从 openclaw.json 中剥离没有活跃模型的空自定义 Provider (内置插件允许 models 为空，保留以防幽灵模型重现)
    fn backup_and_strip_empty_providers(&mut self) -> std::collections::HashMap<String, crate::config::schema::ProviderConfig> {
        let mut backups = std::collections::HashMap::new();
        let mut keys_to_remove = Vec::new();
        
        for (provider_id, provider) in &self.config.models.providers {
            if provider.models.is_empty() && !is_bundled_provider(provider_id) {
                keys_to_remove.push(provider_id.clone());
            }
        }
        
        for key in keys_to_remove {
            if let Some(removed_provider) = self.config.models.providers.remove(&key) {
                backups.insert(key, removed_provider);
            }
        }
        
        backups
    }

    /// 将备份的空 Provider 重新还原拼回到内存配置中，保障内存数据与前端交互一致
    fn restore_empty_providers(&mut self, backups: &std::collections::HashMap<String, crate::config::schema::ProviderConfig>) {
        for (provider_id, provider) in backups {
            if !self.config.models.providers.contains_key(provider_id) {
                self.config.models.providers.insert(provider_id.clone(), provider.clone());
            }
        }
    }

    /// 加载配置文件与元数据
    pub fn load(&mut self) -> Result<(), String> {
        // 1. 读取主配置文件
        if self.config_path.exists() {
            let content = fs::read_to_string(&self.config_path)
                .map_err(|e| format!("Failed to read config file: {}", e))?;
            
            // 使用 json5 解析，兼容注释与尾部逗号
            let config: OpenClawConfig = json5::from_str(&content)
                .map_err(|e| format!("Failed to parse config file as JSON5: {}", e))?;
            self.config = config;
        } else {
            self.config = OpenClawConfig::default();
        }

        // 2. 读取元数据文件
        if self.meta_path.exists() {
            let content = fs::read_to_string(&self.meta_path)
                .map_err(|e| format!("Failed to read metadata file: {}", e))?;
            let metadata: ManagerMetadata = serde_json::from_str(&content)
                .map_err(|e| format!("Failed to parse metadata file: {}", e))?;
            self.metadata = metadata;
        } else {
            self.metadata = ManagerMetadata::default();
        }

        // 3. 根据禁用元数据修剪配置中的活跃模型
        self.apply_disabled_filter();

        // 4. 清理任何反序列化阶段由于错误被包含进来的 "extra" 非法属性项
        self.clean_extra_fields();

        // 5. 将被禁用的空 Provider 配置从元数据备份中还原拼回到内存中
        let provider_backups = self.metadata.disabled_provider_configs.clone();
        self.restore_empty_providers(&provider_backups);

        // 6. 将被禁用的模型配置从元数据备份中还原拼回到内存配置里，以备前端渲染和管理
        let backups = self.metadata.disabled_model_configs.clone();
        self.restore_disabled_models(&backups);

        Ok(())
    }

    /// 写入配置文件与元数据
    pub fn save(&mut self) -> Result<(), String> {
        // 1. 序列化前，再次彻底清空非法的 "extra" 项以确保纯净
        self.clean_extra_fields();

        // 强力设定模式为 replace，使得 OpenClaw 网关不会自动合并并暴露已被禁用的内置模型
        self.config.models.mode = Some("replace".to_string());

        // 动态根据其是否有活跃模型，启用或停用对应的官方插件，以防空 models 仍然暴露默认模型
        let bundled_ids = vec![
            "openai", "anthropic", "google", "gemini", "minimax", "minimax-cn", 
            "deepseek", "openrouter", "groq", "together", "mistral", "nvidia"
        ];
        for provider_id in bundled_ids {
            let has_active = if let Some(provider_config) = self.config.models.providers.get(provider_id) {
                provider_config.models.iter().any(|m| {
                    let key = format!("{}/{}", provider_id, m.id);
                    !self.metadata.disabled_models.contains(&key)
                })
            } else {
                false
            };
            set_plugin_enabled(&mut self.config.extra, provider_id, has_active);
        }

        // 2. 临时备份并剥离被禁用的模型，使它们不在 openclaw.json 的 models 活跃列表里暴露
        let backups = self.backup_and_strip_disabled_models();
        self.metadata.disabled_model_configs = backups.clone();

        // 3. 剥离完模型后，对任何 models 列表变为空的 Provider 执行备份并物理剥离
        let provider_backups = self.backup_and_strip_empty_providers();
        self.metadata.disabled_provider_configs = provider_backups.clone();

        // 4. 同步把有 apiKey 及其活跃模型的更改写到对应的插件 catalog.json 中去
        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
        for (provider_id, provider_config) in &self.config.models.providers {
            let provider_lower = provider_id.to_lowercase();
            let folder_name = match provider_lower.as_str() {
                "minimax-cn" => "minimax",
                "gemini" => "google",
                _ => &provider_lower,
            };
            let plugin_catalog_path = home.join(".openclaw")
                                          .join("agents")
                                          .join("main")
                                          .join("agent")
                                          .join("plugins")
                                          .join(folder_name)
                                          .join("catalog.json");
            
            if plugin_catalog_path.exists() {
                // 计算当前 Provider 仍然启用的模型（未在 disabled_models 里被禁用的模型）
                let active_models: Vec<crate::config::schema::ModelConfigObject> = provider_config.models
                    .iter()
                    .filter(|m| {
                        let key = format!("{}/{}", provider_id, m.id);
                        !self.metadata.disabled_models.contains(&key)
                    })
                    .cloned()
                    .collect();
                
                let _ = update_plugin_catalog(
                    &plugin_catalog_path,
                    &provider_lower,
                    provider_config.api_key.as_deref(),
                    provider_config.base_url.as_deref(),
                    &active_models,
                );
                if provider_lower == "minimax-cn" {
                    let _ = update_plugin_catalog(
                        &plugin_catalog_path,
                        "minimax",
                        provider_config.api_key.as_deref(),
                        provider_config.base_url.as_deref(),
                        &active_models,
                    );
                }
            }
        }

        // 创建配置文件 parent 目录
        if let Some(parent) = self.config_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create config directory: {}", e))?;
        }

        // 创建元数据文件 parent 目录
        if let Some(parent) = self.meta_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create metadata directory: {}", e))?;
        }

        // 序列化主配置为美化的标准 JSON
        let config_json = serde_json::to_string_pretty(&self.config)
            .map_err(|e| format!("Failed to serialize config: {}", e))?;
        fs::write(&self.config_path, config_json)
            .map_err(|e| format!("Failed to write config file: {}", e))?;

        // 序列化元数据为 JSON
        let meta_json = serde_json::to_string_pretty(&self.metadata)
            .map_err(|e| format!("Failed to serialize metadata: {}", e))?;
        fs::write(&self.meta_path, meta_json)
            .map_err(|e| format!("Failed to write metadata file: {}", e))?;

        // 5. 写入完毕，立即在内存中重新还原拼回这些禁用 Provider 及其模型，保障 ConfigManager 的状态一致性
        self.restore_empty_providers(&provider_backups);
        self.restore_disabled_models(&backups);

        Ok(())
    }

    /// 添加模型
    pub fn add_model(
        &mut self,
        provider_id: &str,
        model_id: &str,
        api_key: Option<&str>,
        base_url: Option<&str>,
    ) -> Result<(), String> {
        // 确保 providers map 初始化
        let provider = self.config.models.providers.entry(provider_id.to_string())
            .or_insert_with(ProviderConfig::default);

        if let Some(key) = api_key {
            provider.api_key = Some(key.to_string());
        }
        if let Some(url) = base_url {
            provider.base_url = Some(url.to_string());
        }

        // 检查 models 列表中是否已存在此 ID，若无则追加
        let exists = provider.models.iter().any(|m| m.id == model_id);
        if !exists {
            provider.models.push(ModelConfigObject {
                id: model_id.to_string(),
                name: Some(model_id.to_string()),
                context_window: None,
                max_tokens: None,
                extra: std::collections::HashMap::new(),
            });
        }

        // 显式添加模型时，如果它处于禁用列表中，则将其重新启用
        let model_key = format!("{}/{}", provider_id, model_id);
        if let Some(pos) = self.metadata.disabled_models.iter().position(|x| x == &model_key) {
            self.metadata.disabled_models.remove(pos);
        }

        Ok(())
    }

    /// 删除模型
    pub fn delete_model(&mut self, provider_id: &str, model_id: &str) -> Result<(), String> {
        let model_key = format!("{}/{}", provider_id, model_id);

        // 1. 从 provider 中移除
        if let Some(provider) = self.config.models.providers.get_mut(provider_id) {
            if let Some(pos) = provider.models.iter().position(|x| x.id == model_id) {
                provider.models.remove(pos);
            }
        }

        // 2. 从默认主模型及备用模型中移除
        if self.config.agents.defaults.model.primary.as_deref() == Some(&model_key) {
            self.config.agents.defaults.model.primary = None;
        }

        let fallbacks = &mut self.config.agents.defaults.model.fallbacks;
        if let Some(pos) = fallbacks.iter().position(|x| x == &model_key) {
            fallbacks.remove(pos);
        }

        // 3. 从禁用列表中清理
        if let Some(pos) = self.metadata.disabled_models.iter().position(|x| x == &model_key) {
            self.metadata.disabled_models.remove(pos);
        }

        Ok(())
    }

    /// 切换模型启用/禁用状态
    pub fn toggle_model(&mut self, provider_id: &str, model_id: &str, enabled: bool) -> Result<(), String> {
        let model_key = format!("{}/{}", provider_id, model_id);

        if enabled {
            // 重新启用模型
            if let Some(pos) = self.metadata.disabled_models.iter().position(|x| x == &model_key) {
                self.metadata.disabled_models.remove(pos);
            }
        } else {
            // 禁用模型
            if !self.metadata.disabled_models.contains(&model_key) {
                self.metadata.disabled_models.push(model_key);
            }
            // 既然被禁用了，要修剪其在配置中的活跃状态
            self.apply_disabled_filter();
        }

        Ok(())
    }

    /// 设置默认主模型
    pub fn set_default_model(&mut self, model_name: &str) -> Result<(), String> {
        // 如果该模型已被禁用，设为默认时自动启用它
        if let Some(pos) = self.metadata.disabled_models.iter().position(|x| x == model_name) {
            self.metadata.disabled_models.remove(pos);
        }

        self.config.agents.defaults.model.primary = Some(model_name.to_string());
        Ok(())
    }

    /// 根据元数据中的禁用列表，在内存配置中剥离禁用的活跃模型
    fn apply_disabled_filter(&mut self) {
        // 检查并清空已被禁用的 primary 模型
        if let Some(ref primary) = self.config.agents.defaults.model.primary {
            if self.metadata.disabled_models.contains(primary) {
                self.config.agents.defaults.model.primary = None;
            }
        }

        // 过滤被禁用的 fallback 模型
        let disabled = &self.metadata.disabled_models;
        self.config.agents.defaults.model.fallbacks.retain(|model| {
            !disabled.contains(model)
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn setup_temp_paths() -> (tempfile::TempDir, PathBuf, PathBuf) {
        let dir = tempdir().unwrap();
        let config_path = dir.path().join("openclaw.json");
        let meta_path = dir.path().join("metadata.json");
        (dir, config_path, meta_path)
    }

    #[test]
    fn test_load_non_existent_config_uses_default() {
        let (_dir, config_path, meta_path) = setup_temp_paths();
        let mut manager = ConfigManager::new(config_path, meta_path);
        
        let res = manager.load();
        assert!(res.is_ok(), "Load on non-existent files should fall back to default successfully");
        assert_eq!(manager.config, OpenClawConfig::default());
        assert_eq!(manager.metadata, ManagerMetadata::default());
    }

    #[test]
    fn test_crud_add_and_delete_model() {
        let (_dir, config_path, meta_path) = setup_temp_paths();
        let mut manager = ConfigManager::new(config_path.clone(), meta_path.clone());
        
        manager.load().unwrap();

        // 1. 添加模型
        manager.add_model("openai", "gpt-4o", Some("key-123"), Some("https://api.openai.com/v1")).unwrap();
        
        let provider = manager.config.models.providers.get("openai").expect("Provider should be added");
        assert_eq!(provider.api_key, Some("key-123".to_string()));
        assert_eq!(provider.base_url, Some("https://api.openai.com/v1".to_string()));
        assert!(provider.models.iter().any(|m| m.id == "gpt-4o"));

        // 保存并重新加载
        manager.save().unwrap();
        
        let mut manager2 = ConfigManager::new(config_path.clone(), meta_path.clone());
        manager2.load().unwrap();
        assert!(manager2.config.models.providers.contains_key("openai"));

        // 2. 删除模型
        manager2.delete_model("openai", "gpt-4o").unwrap();
        let provider2 = manager2.config.models.providers.get("openai").expect("Provider should remain");
        assert!(!provider2.models.iter().any(|m| m.id == "gpt-4o"), "Model should be removed");
        assert_eq!(provider2.api_key, Some("key-123".to_string()));
    }

    #[test]
    fn test_toggle_model_active_status() {
        let (_dir, config_path, meta_path) = setup_temp_paths();
        let mut manager = ConfigManager::new(config_path, meta_path);
        manager.load().unwrap();

        manager.add_model("anthropic", "claude-3-5-sonnet", Some("anth-key"), None).unwrap();
        manager.set_default_model("anthropic/claude-3-5-sonnet").unwrap();

        assert_eq!(manager.config.agents.defaults.model.primary, Some("anthropic/claude-3-5-sonnet".to_string()));

        // 禁用该模型
        manager.toggle_model("anthropic", "claude-3-5-sonnet", false).unwrap();

        assert!(manager.metadata.disabled_models.contains(&"anthropic/claude-3-5-sonnet".to_string()));
        assert_eq!(manager.config.agents.defaults.model.primary, None);

        // 重新启用
        manager.toggle_model("anthropic", "claude-3-5-sonnet", true).unwrap();
        assert!(!manager.metadata.disabled_models.contains(&"anthropic/claude-3-5-sonnet".to_string()));
    }

    #[test]
    fn test_set_default_model() {
        let (_dir, config_path, meta_path) = setup_temp_paths();
        let mut manager = ConfigManager::new(config_path, meta_path);
        manager.load().unwrap();

        manager.add_model("google", "gemini-1.5-pro", Some("gemini-key"), None).unwrap();
        manager.set_default_model("google/gemini-1.5-pro").unwrap();

        assert_eq!(manager.config.agents.defaults.model.primary, Some("google/gemini-1.5-pro".to_string()));
    }
}
