use std::path::{Path, PathBuf};
use std::fs;
use crate::config::schema::{OpenClawConfig, ManagerMetadata, ProviderConfig, ModelConfigObject, HermesConfigYaml, GlobalMetadata};

pub struct ConfigManager {
    global_meta_path: PathBuf,
    pub global_metadata: GlobalMetadata,
    pub config_path: PathBuf,
    pub meta_path: PathBuf,
    pub config: OpenClawConfig,
    pub metadata: ManagerMetadata,
}

impl ConfigManager {
    /// 构造配置管理器
    pub fn new(global_meta_path: PathBuf) -> Self {
        let mut manager = Self {
            global_meta_path,
            global_metadata: GlobalMetadata::default(),
            config_path: PathBuf::new(),
            meta_path: PathBuf::new(),
            config: OpenClawConfig::default(),
            metadata: ManagerMetadata::default(),
        };
        let _ = manager.load_global_metadata();
        manager.resolve_paths();
        manager
    }

    pub fn resolve_paths(&mut self) {
        let base_dir = self.global_meta_path.parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| {
                let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
                home.join(".openclaw")
            });
            
        let active = self.global_metadata.active_agent.as_deref().unwrap_or("openclaw");
        
        if active == "hermes" {
            let hermes_dir = if base_dir.ends_with(".openclaw") {
                base_dir.parent().unwrap_or(&base_dir).join(".hermes")
            } else {
                base_dir.clone()
            };
            self.config_path = hermes_dir.join("config.yaml");
            self.meta_path = hermes_dir.join("model_manager_metadata.json");
        } else {
            let openclaw_dir = if base_dir.ends_with(".openclaw") {
                base_dir.clone()
            } else {
                base_dir.clone()
            };
            self.config_path = openclaw_dir.join("openclaw.json");
            self.meta_path = openclaw_dir.join("model_manager_metadata.json");
        }
    }

    pub fn load_global_metadata(&mut self) -> Result<(), String> {
        if self.global_meta_path.exists() {
            let content = fs::read_to_string(&self.global_meta_path)
                .map_err(|e| format!("Failed to read global metadata: {}", e))?;
            let global: GlobalMetadata = serde_json::from_str(&content)
                .map_err(|e| format!("Failed to parse global metadata: {}", e))?;
            self.global_metadata = global;
        } else {
            self.global_metadata = GlobalMetadata::default();
        }
        Ok(())
    }

    pub fn save_global_metadata(&self) -> Result<(), String> {
        if let Some(parent) = self.global_meta_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let content = serde_json::to_string_pretty(&self.global_metadata)
            .map_err(|e| format!("Failed to serialize global metadata: {}", e))?;
        fs::write(&self.global_meta_path, content)
            .map_err(|e| format!("Failed to write global metadata: {}", e))?;
        Ok(())
    }

    #[cfg(test)]
    pub fn new_test(config_path: PathBuf, meta_path: PathBuf) -> Self {
        Self {
            global_meta_path: meta_path.clone(),
            global_metadata: GlobalMetadata::default(),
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
        // 1. 重新加载全局元数据并更新自适应路径
        self.load_global_metadata()?;
        self.resolve_paths();

        // 2. 读取专属的元数据文件
        if self.meta_path.exists() {
            let content = fs::read_to_string(&self.meta_path)
                .map_err(|e| format!("Failed to read metadata file: {}", e))?;
            let metadata: ManagerMetadata = serde_json::from_str(&content)
                .map_err(|e| format!("Failed to parse metadata file: {}", e))?;
            self.metadata = metadata;
        } else {
            self.metadata = ManagerMetadata::default();
        }

        // 同步全局变量到 metadata 结构中，保障前端字段取值连贯
        self.metadata.active_agent = self.global_metadata.active_agent.clone();
        self.metadata.custom_binary_path = self.global_metadata.custom_binary_path.clone();

        // 3. 根据 active_agent 分支加载不同的主体配置
        let active = self.global_metadata.active_agent.as_deref().unwrap_or("openclaw");
        if active == "hermes" {
            let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
            let hermes_dir = home.join(".hermes");
            let hermes_config_path = hermes_dir.join("config.yaml");
            let hermes_env_path = hermes_dir.join(".env");

            let mut hermes_yaml = HermesConfigYaml::default();
            if hermes_config_path.exists() {
                if let Ok(yaml_content) = fs::read_to_string(&hermes_config_path) {
                    if let Ok(parsed) = serde_yaml::from_str::<HermesConfigYaml>(&yaml_content) {
                        hermes_yaml = parsed;
                    }
                }
            }

            let envs = load_env_file(&hermes_env_path);
            let mut claw_config = OpenClawConfig::default();

            if let Some(ref model_conf) = hermes_yaml.model {
                let model_id = model_conf.default_model.as_ref()
                    .or(model_conf.model.as_ref());
                
                if let (Some(ref prov), Some(ref model)) = (&model_conf.provider, model_id) {
                    claw_config.agents.defaults.model.primary = Some(format!("{}/{}", prov, model));
                }
            }

            // 动态注入内置推荐的官方提供商及模型列表
            let list_providers = crate::scraper::ScraperManager::get_builtin_providers();

            for prov_info in list_providers {
                let prov_id = &prov_info.id;
                let env_key = get_hermes_env_key(prov_id);
                let api_key = envs.get(&env_key).filter(|s| !s.trim().is_empty()).cloned();
                
                let mut prov_config = ProviderConfig::default();
                prov_config.api_key = api_key;

                if let Some(ref model_conf) = hermes_yaml.model {
                    if model_conf.provider.as_deref() == Some(prov_id) && !is_bundled_provider(prov_id) {
                        prov_config.base_url = model_conf.base_url.clone();
                    }
                }

                // 转换内置模型为 ModelConfigObject
                let mut models = Vec::new();
                for m_id in &prov_info.default_models {
                    let model_key = format!("{}/{}", prov_id, m_id);
                    // 核心：若属于已被禁用的模型（包括已被删除的模型），则在内存里直接剥离它
                    if self.metadata.disabled_models.contains(&model_key) 
                        && !self.metadata.disabled_model_configs.iter().any(|b| format!("{}/{}", b.provider_id, b.model.id) == model_key) {
                        continue;
                    }
                    models.push(ModelConfigObject {
                        id: m_id.clone(),
                        name: Some(m_id.clone()),
                        context_window: None,
                        max_tokens: None,
                        extra: std::collections::HashMap::new(),
                    });
                }

                // 如果当前主模型是这个 provider 的，但不在内置推荐列表里，也给它加上
                if let Some(ref primary) = claw_config.agents.defaults.model.primary {
                    if let Some(pos) = primary.find('/') {
                        let primary_prov = &primary[..pos];
                        let primary_model = &primary[pos + 1..];
                        if primary_prov == prov_id && !prov_info.default_models.contains(&primary_model.to_string()) {
                            models.push(ModelConfigObject {
                                id: primary_model.to_string(),
                                name: Some(primary_model.to_string()),
                                context_window: None,
                                max_tokens: None,
                                extra: std::collections::HashMap::new(),
                            });
                        }
                    }
                }

                // 还原用户自定义新增的非内置模型
                for extra in &self.metadata.extra_hermes_models {
                    if extra.provider_id == *prov_id {
                        let model_key = format!("{}/{}", prov_id, extra.model.id);
                        if !self.metadata.disabled_models.contains(&model_key)
                            && !models.iter().any(|m| m.id == extra.model.id) {
                            models.push(extra.model.clone());
                        }
                    }
                }

                prov_config.models = models;
                claw_config.models.providers.insert(prov_id.clone(), prov_config);
            }

            // 还需支持一些其它不在内置推荐里的 Provider（如 novita, zai, kimi-coding-cn, stepfun 等）
            let other_provider_ids = vec![
                "openai-api", "nvidia", "xai", "alibaba", "novita", "zai",
                "kimi-coding", "kimi-coding-cn", "arcee", "gmi", "kilocode", "xiaomi",
                "tencent-tokenhub", "opencode-zen", "opencode-go", "huggingface", "stepfun"
            ];
            for prov_id in other_provider_ids {
                if !claw_config.models.providers.contains_key(prov_id) {
                    let env_key = get_hermes_env_key(prov_id);
                    let api_key = envs.get(&env_key).filter(|s| !s.trim().is_empty()).cloned();
                    let mut prov_config = ProviderConfig::default();
                    prov_config.api_key = api_key;

                    if let Some(ref model_conf) = hermes_yaml.model {
                        if model_conf.provider.as_deref() == Some(prov_id) && !is_bundled_provider(prov_id) {
                            prov_config.base_url = model_conf.base_url.clone();
                        }
                    }

                    // 填充主模型作为唯一模型
                    if let Some(ref primary) = claw_config.agents.defaults.model.primary {
                        if let Some(pos) = primary.find('/') {
                            let primary_prov = &primary[..pos];
                            let primary_model = &primary[pos + 1..];
                            if primary_prov == prov_id {
                                prov_config.models.push(ModelConfigObject {
                                    id: primary_model.to_string(),
                                    name: Some(primary_model.to_string()),
                                    context_window: None,
                                    max_tokens: None,
                                    extra: std::collections::HashMap::new(),
                                });
                            }
                        }
                    }
                    claw_config.models.providers.insert(prov_id.to_string(), prov_config);
                }
            }

            // 确保当前 primary 模型对应的 provider 存在于列表中，不存在则作为自定义 Provider 动态注入（例如 n1n）
            if let Some(ref primary) = claw_config.agents.defaults.model.primary {
                if let Some(pos) = primary.find('/') {
                    let primary_prov = &primary[..pos];
                    let primary_model = &primary[pos + 1..];
                    
                    if !claw_config.models.providers.contains_key(primary_prov) {
                        let env_key = get_hermes_env_key(primary_prov);
                        let api_key = envs.get(&env_key).filter(|s| !s.trim().is_empty()).cloned();
                        let mut prov_config = ProviderConfig::default();
                        prov_config.api_key = api_key;
                        
                        if let Some(ref model_conf) = hermes_yaml.model {
                            if model_conf.provider.as_deref() == Some(primary_prov) && !is_bundled_provider(primary_prov) {
                                prov_config.base_url = model_conf.base_url.clone();
                            }
                        }
                        
                        prov_config.models.push(ModelConfigObject {
                            id: primary_model.to_string(),
                            name: Some(primary_model.to_string()),
                            context_window: None,
                            max_tokens: None,
                            extra: std::collections::HashMap::new(),
                        });
                        
                        claw_config.models.providers.insert(primary_prov.to_string(), prov_config);
                    }
                }
            }

            // 还原用户自定义的完全非内置 Provider 及其模型（add_model_cmd 写入 extra_hermes_models 的数据）
            {
                let builtin_ids: std::collections::HashSet<String> = crate::scraper::ScraperManager::get_builtin_providers()
                    .into_iter().map(|p| p.id).collect();
                let other_known: std::collections::HashSet<&str> = [
                    "openai-api", "nvidia", "xai", "alibaba", "novita", "zai",
                    "kimi-coding", "kimi-coding-cn", "arcee", "gmi", "kilocode", "xiaomi",
                    "tencent-tokenhub", "opencode-zen", "opencode-go", "huggingface", "stepfun"
                ].iter().cloned().collect();

                for extra in &self.metadata.extra_hermes_models {
                    let prov_id = &extra.provider_id;
                    // 只处理完全自定义的 Provider（内置和 other_known 已在上面循环里处理）
                    if builtin_ids.contains(prov_id.as_str()) || other_known.contains(prov_id.as_str()) {
                        continue;
                    }
                    let model_key = format!("{}/{}", prov_id, extra.model.id);
                    if self.metadata.disabled_models.contains(&model_key) {
                        continue;
                    }
                    let custom_hermes_providers = &self.metadata.custom_hermes_providers;
                    let prov_entry = claw_config.models.providers.entry(prov_id.clone())
                        .or_insert_with(|| {
                            // 优先从 custom_hermes_providers 读取持久化的配置
                            if let Some(saved) = custom_hermes_providers.get(prov_id.as_str()) {
                                let mut p = ProviderConfig::default();
                                p.api_key = saved.api_key.clone();
                                p.base_url = saved.base_url.clone();
                                p.api = saved.api.clone();
                                p
                            } else {
                                // 回退：从 .env 读取 apiKey
                                let env_key = get_hermes_env_key(prov_id);
                                let api_key = envs.get(&env_key).filter(|s| !s.trim().is_empty()).cloned();
                                let mut p = ProviderConfig::default();
                                p.api_key = api_key;
                                p
                            }
                        });
                    if !prov_entry.models.iter().any(|m| m.id == extra.model.id) {
                        prov_entry.models.push(extra.model.clone());
                    }
                }
            }

            self.config = claw_config;

            // 同样为 Hermes 运行已被禁用模型的修剪与过滤，以支持内置模型的删除与启用控制
            self.apply_disabled_filter();
            self.clean_extra_fields();
            let provider_backups = self.metadata.disabled_provider_configs.clone();
            self.restore_empty_providers(&provider_backups);
            let backups = self.metadata.disabled_model_configs.clone();
            self.restore_disabled_models(&backups);

            return Ok(());
        }

        // 3. 如果是 openclaw，则按原逻辑加载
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

        // 根据禁用元数据修剪配置中的活跃模型
        self.apply_disabled_filter();

        // 清理任何反序列化阶段由于错误被包含进来的 "extra" 非法属性项
        self.clean_extra_fields();

        // 将被禁用的空 Provider 配置从元数据备份中还原拼回到内存中
        let provider_backups = self.metadata.disabled_provider_configs.clone();
        self.restore_empty_providers(&provider_backups);

        // 将被禁用的模型配置从元数据备份中还原拼回到内存配置里，以备前端渲染和管理
        let backups = self.metadata.disabled_model_configs.clone();
        self.restore_disabled_models(&backups);

        // 确保当前 primary 模型对应的 provider 在 OpenClaw 侧同样存在，不存在则作为自定义 Provider 动态注入（例如 n1n）
        if let Some(ref primary) = self.config.agents.defaults.model.primary {
            if let Some(pos) = primary.find('/') {
                let primary_prov = &primary[..pos];
                let primary_model = &primary[pos + 1..];
                
                if !self.config.models.providers.contains_key(primary_prov) {
                    let mut prov_config = ProviderConfig::default();
                    
                    prov_config.models.push(ModelConfigObject {
                        id: primary_model.to_string(),
                        name: Some(primary_model.to_string()),
                        context_window: None,
                        max_tokens: None,
                        extra: std::collections::HashMap::new(),
                    });
                    
                    self.config.models.providers.insert(primary_prov.to_string(), prov_config);
                }
            }
        }

        Ok(())
    }

    /// 写入配置文件与元数据
    pub fn save(&mut self) -> Result<(), String> {
        // 同步把前端回传的 active_agent 和 custom_binary_path 保存到全局元数据中
        self.global_metadata.active_agent = self.metadata.active_agent.clone();
        self.global_metadata.custom_binary_path = self.metadata.custom_binary_path.clone();
        self.save_global_metadata()?;
        self.resolve_paths();

        // 如果是 hermes，则处理并写回 hermes 配置
        let active = self.global_metadata.active_agent.as_deref().unwrap_or("openclaw");
        if active == "hermes" {
            let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
            let hermes_dir = home.join(".hermes");
            let hermes_config_path = hermes_dir.join("config.yaml");
            let hermes_env_path = hermes_dir.join(".env");

            // 1. 读取原有的 config.yaml，避免覆盖其他键值对
            let mut hermes_yaml = HermesConfigYaml::default();
            if hermes_config_path.exists() {
                if let Ok(yaml_content) = fs::read_to_string(&hermes_config_path) {
                    if let Ok(parsed) = serde_yaml::from_str::<HermesConfigYaml>(&yaml_content) {
                        hermes_yaml = parsed;
                    }
                }
            }

            // 2. 从 self.config (OpenClawConfig 格式) 中更新 model
            let mut model_conf = hermes_yaml.model.unwrap_or_default();
            if let Some(ref primary) = self.config.agents.defaults.model.primary {
                if let Some(pos) = primary.find('/') {
                    let provider = primary[..pos].to_string();
                    let model = primary[pos + 1..].to_string();
                    model_conf.provider = Some(provider.clone());
                    model_conf.default_model = Some(model);

                    // 同步 base_url
                    if let Some(prov_config) = self.config.models.providers.get(&provider) {
                        model_conf.base_url = prov_config.base_url.clone();
                    }
                }
            }
            hermes_yaml.model = Some(model_conf);

            // 3. 更新 .env
            let mut envs = load_env_file(&hermes_env_path);
            for (prov_id, prov_config) in &self.config.models.providers {
                let env_key = get_hermes_env_key(prov_id);
                let val = prov_config.api_key.as_deref().unwrap_or("").trim().to_string();
                envs.insert(env_key, val);
            }
            save_env_file(&hermes_env_path, &envs)?;

            // 4. 计算并持久化用户自定义新增的非内置模型到 extra_hermes_models
            {
                let builtin_providers = crate::scraper::ScraperManager::get_builtin_providers();
                let other_known: std::collections::HashSet<&str> = [
                    "openai-api", "nvidia", "xai", "alibaba", "novita", "zai",
                    "kimi-coding", "kimi-coding-cn", "arcee", "gmi", "kilocode", "xiaomi",
                    "tencent-tokenhub", "opencode-zen", "opencode-go", "huggingface", "stepfun"
                ].iter().cloned().collect();

                let mut extra_models: Vec<crate::config::schema::ModelConfigBackup> = Vec::new();
                let mut custom_providers: std::collections::HashMap<String, ProviderConfig> = std::collections::HashMap::new();

                for prov_info in &builtin_providers {
                    if let Some(prov_config) = self.config.models.providers.get(&prov_info.id) {
                        for model in &prov_config.models {
                            if !prov_info.default_models.contains(&model.id) {
                                extra_models.push(crate::config::schema::ModelConfigBackup {
                                    provider_id: prov_info.id.clone(),
                                    model: model.clone(),
                                });
                            }
                        }
                    }
                }
                // 同时保留非内置 provider（其他自定义 provider 的所有模型都算 extra）
                let builtin_ids: std::collections::HashSet<_> = builtin_providers.iter().map(|p| p.id.clone()).collect();
                for (prov_id, prov_config) in &self.config.models.providers {
                    if !builtin_ids.contains(prov_id) {
                        for model in &prov_config.models {
                            extra_models.push(crate::config::schema::ModelConfigBackup {
                                provider_id: prov_id.clone(),
                                model: model.clone(),
                            });
                        }
                        // 若是完全自定义（也不在 other_known 里），额外持久化 Provider 级配置
                        if !other_known.contains(prov_id.as_str()) {
                            let mut saved_config = ProviderConfig::default();
                            saved_config.api_key = prov_config.api_key.clone();
                            saved_config.base_url = prov_config.base_url.clone();
                            saved_config.api = prov_config.api.clone();
                            custom_providers.insert(prov_id.clone(), saved_config);
                        }
                    }
                }
                self.metadata.extra_hermes_models = extra_models;
                self.metadata.custom_hermes_providers = custom_providers;
            }

            // 5. 写回 config.yaml
            let yaml_content = serde_yaml::to_string(&hermes_yaml)
                .map_err(|e| format!("Failed to serialize config to YAML: {}", e))?;
            
            if let Some(parent) = hermes_config_path.parent() {
                fs::create_dir_all(parent).map_err(|e| format!("Failed to create hermes dir: {}", e))?;
            }
            fs::write(&hermes_config_path, yaml_content)
                .map_err(|e| format!("Failed to write config.yaml: {}", e))?;

            // 6. 保存元数据
            if let Some(parent) = self.meta_path.parent() {
                fs::create_dir_all(parent).map_err(|e| format!("Failed to create metadata dir: {}", e))?;
            }
            let meta_json = serde_json::to_string_pretty(&self.metadata)
                .map_err(|e| format!("Failed to serialize metadata: {}", e))?;
            fs::write(&self.meta_path, meta_json)
                .map_err(|e| format!("Failed to write metadata file: {}", e))?;

            return Ok(());
        }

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
        api: Option<&str>,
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
        if let Some(api_val) = api {
            provider.api = Some(api_val.to_string());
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

        // 3. 标记为已被禁用（供内置模型删除过滤使用）
        if !self.metadata.disabled_models.contains(&model_key) {
            self.metadata.disabled_models.push(model_key.clone());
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

fn load_env_file(path: &Path) -> std::collections::HashMap<String, String> {
    let mut map = std::collections::HashMap::new();
    if let Ok(content) = fs::read_to_string(path) {
        for line in content.lines() {
            let line = line.trim();
            if line.starts_with('#') || line.is_empty() {
                continue;
            }
            if let Some(pos) = line.find('=') {
                let k = line[..pos].trim().to_string();
                let mut v = line[pos + 1..].trim();
                if (v.starts_with('"') && v.ends_with('"')) || (v.starts_with('\'') && v.ends_with('\'')) {
                    if v.len() >= 2 {
                        v = &v[1..v.len() - 1];
                    }
                }
                map.insert(k, v.to_string());
            }
        }
    }
    map
}

fn save_env_file(path: &Path, envs: &std::collections::HashMap<String, String>) -> Result<(), String> {
    let mut lines = Vec::new();
    if path.exists() {
        if let Ok(content) = fs::read_to_string(path) {
            let mut updated_keys = std::collections::HashSet::new();
            for line in content.lines() {
                let trimmed = line.trim();
                if trimmed.starts_with('#') || trimmed.is_empty() {
                    lines.push(line.to_string());
                    continue;
                }
                if let Some(pos) = trimmed.find('=') {
                    let k = trimmed[..pos].trim();
                    if let Some(new_val) = envs.get(k) {
                        if !new_val.is_empty() {
                            lines.push(format!("{}={}", k, new_val));
                        }
                        updated_keys.insert(k.to_string());
                    } else {
                        lines.push(line.to_string());
                    }
                } else {
                    lines.push(line.to_string());
                }
            }
            for (k, v) in envs {
                if !updated_keys.contains(k) && !v.is_empty() {
                    lines.push(format!("{}={}", k, v));
                }
            }
        }
    } else {
        for (k, v) in envs {
            if !v.is_empty() {
                lines.push(format!("{}={}", k, v));
            }
        }
    }

    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    fs::write(path, lines.join("\n") + "\n").map_err(|e| format!("Failed to write env file: {}", e))?;
    Ok(())
}

fn get_hermes_env_key(provider_id: &str) -> String {
    let provider_lower = provider_id.to_lowercase();
    let suffix = match provider_lower.as_str() {
        "huggingface" | "hf" => "TOKEN",
        _ => "API_KEY",
    };
    let var_base = match provider_lower.as_str() {
        "openai" | "openai-api" => "OPENAI",
        "anthropic" | "claude" | "claude-code" => "ANTHROPIC",
        "google" | "gemini" => "GEMINI",
        "deepseek" => "DEEPSEEK",
        "openrouter" => "OPENROUTER",
        "minimax" => "MINIMAX",
        "minimax-cn" => "MINIMAX_CN",
        "nvidia" => "NVIDIA",
        "xai" | "grok" => "XAI",
        "alibaba" | "alibaba-coding-plan" => "DASHSCOPE",
        "novita" => "NOVITA",
        "zai" => "GLM",
        "kimi-coding" => "KIMI",
        "kimi-coding-cn" | "kimi-cn" | "moonshot-cn" => "KIMI_CN",
        "arcee" | "arcee-ai" | "arceeai" => "ARCEEAI",
        "gmi" | "gmi-cloud" | "gmicloud" => "GMI",
        "kilocode" => "KILOCODE",
        "xiaomi" | "mimo" | "xiaomi-mimo" => "XIAOMI",
        "tencent-tokenhub" | "tencent" | "tokenhub" | "tencentmaas" => "TOKENHUB",
        "opencode-zen" => "OPENCODE_ZEN",
        "opencode-go" => "OPENCODE_GO",
        "huggingface" | "hf" => "HF",
        "stepfun" => "STEPFUN",
        _ => return format!("{}_API_KEY", provider_id.to_uppercase()),
    };
    format!("{}_{}", var_base, suffix)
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
        let mut manager = ConfigManager::new_test(config_path, meta_path);
        
        let res = manager.load();
        assert!(res.is_ok(), "Load on non-existent files should fall back to default successfully");
        assert_eq!(manager.config, OpenClawConfig::default());
        assert_eq!(manager.metadata, ManagerMetadata::default());
    }

    #[test]
    fn test_crud_add_and_delete_model() {
        let (_dir, config_path, meta_path) = setup_temp_paths();
        let mut manager = ConfigManager::new_test(config_path.clone(), meta_path.clone());
        
        manager.load().unwrap();

        // 1. 添加模型
        manager.add_model("openai", "gpt-4o", Some("key-123"), Some("https://api.openai.com/v1"), Some("openai-completions")).unwrap();
        
        let provider = manager.config.models.providers.get("openai").expect("Provider should be added");
        assert_eq!(provider.api_key, Some("key-123".to_string()));
        assert_eq!(provider.base_url, Some("https://api.openai.com/v1".to_string()));
        assert_eq!(provider.api, Some("openai-completions".to_string()));
        assert!(provider.models.iter().any(|m| m.id == "gpt-4o"));

        // 保存并重新加载
        manager.save().unwrap();
        
        let mut manager2 = ConfigManager::new_test(config_path.clone(), meta_path.clone());
        manager2.load().unwrap();
        assert!(manager2.config.models.providers.contains_key("openai"));
        let provider_reloaded = manager2.config.models.providers.get("openai").expect("Provider should remain");
        assert_eq!(provider_reloaded.api, Some("openai-completions".to_string()));

        // 2. 删除模型
        manager2.delete_model("openai", "gpt-4o").unwrap();
        let provider2 = manager2.config.models.providers.get("openai").expect("Provider should remain");
        assert!(!provider2.models.iter().any(|m| m.id == "gpt-4o"), "Model should be removed");
        assert_eq!(provider2.api_key, Some("key-123".to_string()));
    }

    #[test]
    fn test_toggle_model_active_status() {
        let (_dir, config_path, meta_path) = setup_temp_paths();
        let mut manager = ConfigManager::new_test(config_path, meta_path);
        manager.load().unwrap();

        manager.add_model("anthropic", "claude-3-5-sonnet", Some("anth-key"), None, None).unwrap();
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
        let mut manager = ConfigManager::new_test(config_path, meta_path);
        manager.load().unwrap();

        manager.add_model("google", "gemini-1.5-pro", Some("gemini-key"), None, None).unwrap();
        manager.set_default_model("google/gemini-1.5-pro").unwrap();

        assert_eq!(manager.config.agents.defaults.model.primary, Some("google/gemini-1.5-pro".to_string()));
    }

    #[test]
    fn test_delete_model_persistence() {
        let (_dir, config_path, meta_path) = setup_temp_paths();
        let mut manager = ConfigManager::new_test(config_path.clone(), meta_path.clone());
        manager.load().unwrap();
        manager.add_model("openai", "gpt-4o", Some("key-123"), None, None).unwrap();
        manager.save().unwrap();
        
        // 删除它
        manager.delete_model("openai", "gpt-4o").unwrap();
        manager.save().unwrap();
        
        // 重新加载并验证
        let mut manager2 = ConfigManager::new_test(config_path, meta_path);
        manager2.load().unwrap();
        let provider = manager2.config.models.providers.get("openai");
        if let Some(prov) = provider {
            assert!(!prov.models.iter().any(|m| m.id == "gpt-4o"), "gpt-4o should be permanently removed from disk");
        }
    }
}
