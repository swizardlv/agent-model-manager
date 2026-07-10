pub mod config;
pub mod scraper;
pub mod lifecycle;

use std::path::{Path, PathBuf};
use std::fs;
use std::sync::Mutex;

use tauri::State;

use crate::config::{ConfigManager, OpenClawConfig, schema::ManagerMetadata};
use crate::scraper::{ScraperManager, ProviderInfo};
use crate::lifecycle::ProcessManager;

pub struct ConfigState(pub Mutex<ConfigManager>);
pub struct ProcessState(pub Mutex<ProcessManager>);

// 辅助函数：获取默认的路径
fn get_paths() -> (PathBuf, PathBuf) {
    let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    let dir = home.join(".openclaw");
    let config_path = dir.join("openclaw.json");
    let meta_path = dir.join("model_manager_metadata.json");
    (config_path, meta_path)
}

#[tauri::command]
fn get_config(state: State<'_, ConfigState>) -> Result<(OpenClawConfig, ManagerMetadata), String> {
    println!("[DEBUG] get_config Tauri command invoked");
    let mut manager = state.0.lock().map_err(|e| e.to_string())?;
    manager.load()?;
    println!("[DEBUG] get_config loaded config successfully");
    Ok((manager.config.clone(), manager.metadata.clone()))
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

#[tauri::command]
fn save_config(
    state: State<'_, ConfigState>,
    config: OpenClawConfig,
    metadata: ManagerMetadata,
) -> Result<(), String> {
    println!("[DEBUG] save_config Tauri command invoked");
    
    // 同步把有 apiKey 及其活跃模型的更改写到对应的插件 catalog.json 中去
    let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    for (provider_id, provider_config) in &config.models.providers {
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
            // 过滤此 provider 的活跃模型（未被禁用的模型）
            let active_models: Vec<crate::config::schema::ModelConfigObject> = provider_config.models
                .iter()
                .filter(|m| {
                    let key = format!("{}/{}", provider_id, m.id);
                    !metadata.disabled_models.contains(&key)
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

    let mut manager = state.0.lock().map_err(|e| e.to_string())?;
    manager.config = config;
    manager.metadata = metadata;
    manager.save()?;
    println!("[DEBUG] save_config completed successfully");
    Ok(())
}

#[tauri::command]
fn add_model_cmd(
    state: State<'_, ConfigState>,
    provider_id: String,
    model_id: String,
    api_key: Option<String>,
    base_url: Option<String>,
) -> Result<(), String> {
    let mut manager = state.0.lock().map_err(|e| e.to_string())?;
    let _ = manager.load();
    manager.add_model(
        &provider_id,
        &model_id,
        api_key.as_deref(),
        base_url.as_deref(),
    )?;
    manager.save()?;
    Ok(())
}

#[tauri::command]
fn delete_model_cmd(
    state: State<'_, ConfigState>,
    provider_id: String,
    model_id: String,
) -> Result<(), String> {
    let mut manager = state.0.lock().map_err(|e| e.to_string())?;
    let _ = manager.load();
    manager.delete_model(&provider_id, &model_id)?;
    manager.save()?;
    Ok(())
}

#[tauri::command]
fn toggle_model_cmd(
    state: State<'_, ConfigState>,
    provider_id: String,
    model_id: String,
    enabled: bool,
) -> Result<(), String> {
    let mut manager = state.0.lock().map_err(|e| e.to_string())?;
    let _ = manager.load();
    manager.toggle_model(&provider_id, &model_id, enabled)?;
    manager.save()?;
    Ok(())
}

#[tauri::command]
fn set_default_model_cmd(state: State<'_, ConfigState>, model_name: String) -> Result<(), String> {
    let mut manager = state.0.lock().map_err(|e| e.to_string())?;
    let _ = manager.load();
    manager.set_default_model(&model_name)?;
    manager.save()?;
    Ok(())
}

#[tauri::command]
async fn fetch_providers_cmd() -> Result<Vec<ProviderInfo>, String> {
    ScraperManager::fetch_providers().await
}

#[tauri::command]
async fn fetch_custom_endpoint_cmd(url: String, api_key: Option<String>) -> Result<Vec<String>, String> {
    ScraperManager::fetch_custom_endpoint_models(&url, api_key.as_deref()).await
}

#[tauri::command]
async fn validate_model_cmd(
    base_url: String,
    api_key: String,
    model_id: String,
) -> Result<u128, String> {
    ScraperManager::validate_connectivity(&base_url, &api_key, &model_id).await
}

fn get_env_from_file(file_path: &Path, env_key: &str) -> Option<String> {
    if let Ok(content) = fs::read_to_string(file_path) {
        for line in content.lines() {
            let line = line.trim();
            if line.starts_with('#') || line.is_empty() {
                continue;
            }
            if let Some(pos) = line.find('=') {
                let k = line[..pos].trim();
                if k == env_key {
                    let mut v = line[pos + 1..].trim();
                    if (v.starts_with('"') && v.ends_with('"')) || (v.starts_with('\'') && v.ends_with('\'')) {
                        if v.len() >= 2 {
                            v = &v[1..v.len() - 1];
                        }
                    }
                    return Some(v.to_string());
                }
            }
        }
    }
    None
}

fn get_key_from_portal_oauth(file_path: &Path) -> Option<String> {
    if let Ok(content) = fs::read_to_string(file_path) {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&content) {
            if let Some(token) = val.get("access_token").and_then(|v| v.as_str()) {
                return Some(token.to_string());
            }
        }
    }
    None
}

fn get_key_from_codex_auth(file_path: &Path) -> Option<String> {
    if let Ok(content) = fs::read_to_string(file_path) {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&content) {
            if let Some(token) = val.get("tokens")
                                   .and_then(|t| t.get("access_token"))
                                   .and_then(|v| v.as_str()) {
                return Some(token.to_string());
            }
        }
    }
    None
}

fn get_key_from_claude_credentials(file_path: &Path) -> Option<String> {
    if let Ok(content) = fs::read_to_string(file_path) {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&content) {
            if let Some(token) = val.get("claudeAiOauth")
                                   .and_then(|o| o.get("accessToken"))
                                   .and_then(|v| v.as_str()) {
                return Some(token.to_string());
            }
        }
    }
    None
}

fn get_minimax_key_from_mavis_config(file_path: &Path) -> Option<String> {
    if let Ok(content) = fs::read_to_string(file_path) {
        let mut in_provider = false;
        let mut in_minimax = false;
        let mut in_options = false;
        
        for line in content.lines() {
            let trimmed = line.trim();
            let indent = line.len() - line.trim_start().len();
            
            if trimmed.starts_with('#') || trimmed.is_empty() {
                continue;
            }
            
            if trimmed == "provider:" {
                in_provider = true;
                in_minimax = false;
                in_options = false;
                continue;
            }
            
            if in_provider {
                if indent == 0 {
                    in_provider = false;
                    in_minimax = false;
                    in_options = false;
                    continue;
                }
                
                if trimmed == "minimax:" {
                    in_minimax = true;
                    in_options = false;
                    continue;
                }
                
                if in_minimax {
                    if indent <= 2 && trimmed != "minimax:" {
                        in_minimax = false;
                        in_options = false;
                        continue;
                    }
                    
                    if trimmed == "options:" {
                        in_options = true;
                        continue;
                    }
                    
                    if in_options {
                        if indent <= 4 && trimmed != "options:" {
                            in_options = false;
                            continue;
                        }
                        
                        if trimmed.starts_with("apiKey:") {
                            let parts: Vec<&str> = trimmed.splitn(2, ':').collect();
                            if parts.len() == 2 {
                                let mut val = parts[1].trim();
                                if (val.starts_with('"') && val.ends_with('"')) || (val.starts_with('\'') && val.ends_with('\'')) {
                                    if val.len() >= 2 {
                                        val = &val[1..val.len() - 1];
                                    }
                                }
                                return Some(val.to_string());
                            }
                        }
                    }
                }
            }
        }
    }
    None
}

fn get_key_from_plugin_catalog(file_path: &Path, provider_id: &str) -> Option<String> {
    if let Ok(content) = fs::read_to_string(file_path) {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&content) {
            if let Some(token) = val.get("providers")
                                   .and_then(|p| p.get(provider_id))
                                   .and_then(|k| k.get("apiKey"))
                                   .and_then(|v| v.as_str()) {
                return Some(token.to_string());
            }
        }
    }
    None
}

#[tauri::command]
fn get_provider_default_key_cmd(provider_id: String) -> Option<String> {
    let provider_lower = provider_id.to_lowercase();
    let env_var_name = match provider_lower.as_str() {
        "openai" => "OPENAI_API_KEY",
        "nvidia" => "NVIDIA_API_KEY",
        "deepseek" => "DEEPSEEK_API_KEY",
        "anthropic" => "ANTHROPIC_API_KEY",
        "google" | "gemini" => "GEMINI_API_KEY",
        "minimax" | "minimax-cn" => "MINIMAX_API_KEY",
        _ => return None,
    };
    
    // 1. 优先尝试系统环境变量
    if let Ok(val) = std::env::var(env_var_name) {
        if !val.is_empty() {
            return Some(val);
        }
    }
    
    let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    
    // 2. 优先从 openclaw 插件目录的 catalog.json 物理文件读取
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
    
    let mut resolved_key = get_key_from_plugin_catalog(&plugin_catalog_path, &provider_lower);
    if resolved_key.is_none() && provider_lower == "minimax-cn" {
        resolved_key = get_key_from_plugin_catalog(&plugin_catalog_path, "minimax");
    }
    
    // 3. 如果没读到，尝试从官方/第三方其它独立凭证物理文件读取
    if resolved_key.is_none() {
        resolved_key = match provider_lower.as_str() {
            "minimax" | "minimax-cn" => {
                let minimax_path = home.join(".minimax").join("oauth_creds.json");
                let mut key = get_key_from_portal_oauth(&minimax_path);
                if key.is_none() {
                    // Mavis (MiniMax Agent) 配置
                    let mavis_path = home.join(".mavis").join("config.yaml");
                    key = get_minimax_key_from_mavis_config(&mavis_path);
                }
                key
            }
            "google" | "gemini" => {
                let gemini_path = home.join(".gemini").join("oauth_creds.json");
                get_key_from_portal_oauth(&gemini_path)
            }
            "openai" => {
                let codex_path = home.join(".codex").join("auth.json");
                get_key_from_codex_auth(&codex_path)
            }
            "anthropic" => {
                let claude_path = home.join(".claude").join(".credentials.json");
                get_key_from_claude_credentials(&claude_path)
            }
            _ => None,
        };
    }

    // 4. 作为 fallback 尝试当前目录下的 .env 读取
    if resolved_key.is_none() {
        resolved_key = get_env_from_file(Path::new(".env"), env_var_name);
    }
    
    // 5. 尝试从 ~/.openclaw/.env 读取
    if resolved_key.is_none() {
        let openclaw_env = home.join(".openclaw").join(".env");
        resolved_key = get_env_from_file(&openclaw_env, env_var_name);
    }
    
    if let Some(ref key) = resolved_key {
        std::env::set_var(env_var_name, key);
        return Some(key.clone());
    }
    
    None
}

#[tauri::command]
fn start_process_cmd(state: State<'_, ProcessState>, binary_path: String) -> Result<u32, String> {
    println!("[DEBUG] start_process_cmd command invoked with path: '{}'", binary_path);
    let mut manager = state.0.lock().map_err(|e| e.to_string())?;
    *manager = ProcessManager::new(&binary_path);
    let res = manager.start();
    println!("[DEBUG] start_process_cmd result: {:?}", res);
    res
}

#[tauri::command]
fn stop_process_cmd(state: State<'_, ProcessState>) -> Result<(), String> {
    println!("[DEBUG] stop_process_cmd command invoked");
    let mut manager = state.0.lock().map_err(|e| e.to_string())?;
    let res = manager.stop();
    println!("[DEBUG] stop_process_cmd result: {:?}", res);
    res
}

#[tauri::command]
fn hot_restart_cmd(state: State<'_, ProcessState>, binary_path: String) -> Result<u32, String> {
    println!("[DEBUG] hot_restart_cmd command invoked with path: '{}'", binary_path);
    let mut manager = state.0.lock().map_err(|e| e.to_string())?;
    manager.binary_path = binary_path;
    let res = manager.hot_restart();
    println!("[DEBUG] hot_restart_cmd result: {:?}", res);
    res
}

#[tauri::command]
fn check_process_running_cmd(state: State<'_, ProcessState>) -> bool {
    if let Ok(manager) = state.0.lock() {
        manager.is_running()
    } else {
        false
    }
}

#[tauri::command]
fn get_gateway_logs(state: State<'_, ProcessState>) -> Vec<String> {
    if let Ok(manager) = state.0.lock() {
        manager.ensure_logs_follow_running();
        manager.logs.lock().unwrap().clone()
    } else {
        Vec::new()
    }
}

#[tauri::command]
fn validate_binary_path_cmd(path: String) -> bool {
    println!("[DEBUG] validate_binary_path_cmd invoked with path: '{}'", path);
    let mut parts = path.split_whitespace();
    if let Some(program) = parts.next() {
        let path_obj = std::path::Path::new(program);
        if path_obj.is_absolute() || program.contains('/') || program.contains('\\') {
            let exists = path_obj.exists() && path_obj.is_file();
            println!("[DEBUG] validate_binary_path_cmd absolute check for '{}': exists={}", program, exists);
            exists
        } else {
            let exists = if let Ok(paths_env) = std::env::var("PATH") {
                std::env::split_paths(&paths_env).any(|dir| {
                    let full_path = dir.join(program);
                    full_path.exists() && full_path.is_file()
                })
            } else {
                false
            };
            println!("[DEBUG] validate_binary_path_cmd PATH check for '{}': exists={}", program, exists);
            exists
        }
    } else {
        println!("[DEBUG] validate_binary_path_cmd: empty path");
        false
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let (config_path, meta_path) = get_paths();
    let mut config_manager = ConfigManager::new(config_path, meta_path);
    
    // 如果加载的元数据中包含自定义的执行路径，则默认使用它，否则退回 openclaw
    let default_binary = if let Ok(_) = config_manager.load() {
        config_manager.metadata.custom_binary_path.clone().unwrap_or_else(|| "openclaw".to_string())
    } else {
        "openclaw".to_string()
    };

    let process_manager = ProcessManager::new(&default_binary);

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(ConfigState(Mutex::new(config_manager)))
        .manage(ProcessState(Mutex::new(process_manager)))
        .invoke_handler(tauri::generate_handler![
            get_config,
            save_config,
            add_model_cmd,
            delete_model_cmd,
            toggle_model_cmd,
            set_default_model_cmd,
            fetch_providers_cmd,
            fetch_custom_endpoint_cmd,
            validate_model_cmd,
            start_process_cmd,
            stop_process_cmd,
            hot_restart_cmd,
            check_process_running_cmd,
            get_gateway_logs,
            validate_binary_path_cmd,
            get_provider_default_key_cmd
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
