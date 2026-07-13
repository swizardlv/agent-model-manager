use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct ProviderInfo {
    pub id: String,
    pub name: String,
    pub default_models: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct SubscriptionModelList {
    pub models: Vec<String>,
}

/// 抓取与订阅管理模块存根
pub struct ScraperManager;

#[derive(Deserialize)]
struct OpenAiModelData {
    id: String,
}

#[derive(Deserialize)]
struct OpenAiModelsResponse {
    data: Vec<OpenAiModelData>,
}

#[derive(Deserialize)]
struct CustomModelsResponse {
    models: Vec<String>,
}

impl ScraperManager {
    /// 获取内置的备用 Provider 与模型映射
    pub fn get_builtin_providers() -> Vec<ProviderInfo> {
        vec![
            ProviderInfo {
                id: "openai".to_string(),
                name: "OpenAI".to_string(),
                default_models: vec![
                    "gpt-4o".to_string(),
                    "gpt-4o-mini".to_string(),
                    "o1-preview".to_string(),
                    "o1-mini".to_string(),
                ],
            },
            ProviderInfo {
                id: "anthropic".to_string(),
                name: "Anthropic".to_string(),
                default_models: vec![
                    "claude-3-5-sonnet".to_string(),
                    "claude-3-5-haiku".to_string(),
                    "claude-3-opus".to_string(),
                ],
            },
            ProviderInfo {
                id: "google".to_string(),
                name: "Google (Gemini)".to_string(),
                default_models: vec![
                    "gemini-1.5-pro".to_string(),
                    "gemini-1.5-flash".to_string(),
                    "gemini-2.0-flash-exp".to_string(),
                ],
            },
            ProviderInfo {
                id: "deepseek".to_string(),
                name: "DeepSeek".to_string(),
                default_models: vec![
                    "deepseek-chat".to_string(),
                    "deepseek-coder".to_string(),
                ],
            },
            ProviderInfo {
                id: "openrouter".to_string(),
                name: "OpenRouter".to_string(),
                default_models: vec![
                    "meta-llama/llama-3.1-405b-instruct".to_string(),
                    "gryphe/mythomax-l2-13b".to_string(),
                ],
            },
            ProviderInfo {
                id: "groq".to_string(),
                name: "Groq".to_string(),
                default_models: vec![
                    "llama-3.1-70b-versatile".to_string(),
                    "mixtral-8x7b-32768".to_string(),
                ],
            },
            ProviderInfo {
                id: "minimax".to_string(),
                name: "MiniMax".to_string(),
                default_models: vec![
                    "MiniMax-M3".to_string(),
                    "MiniMax-M2.7".to_string(),
                    "MiniMax-M2.7-highspeed".to_string(),
                ],
            },
            ProviderInfo {
                id: "minimax-cn".to_string(),
                name: "MiniMax (CN)".to_string(),
                default_models: vec![
                    "MiniMax-M3".to_string(),
                    "MiniMax-M2.7".to_string(),
                    "MiniMax-M2.7-highspeed".to_string(),
                ],
            },
        ]
    }

    /// 从 docs.openclaw.ai HTML 内容中解析 Provider 列表
    pub fn parse_providers_html(html: &str) -> Vec<ProviderInfo> {
        use scraper::{Html, Selector};
        let document = Html::parse_document(html);
        
        // 选中 sidebar 中 nav-section 下的 nav-link，或者是在 main 区域中的 provider 列表
        // 根据 docs.openclaw.ai 的 DOM 结构：<a class="nav-link" href="/providers/xxx">
        let selector = Selector::parse("aside.sidebar nav section.nav-section a.nav-link").unwrap();
        
        let mut providers = Vec::new();
        
        let mut builtin_map: HashMap<String, Vec<String>> = HashMap::new();
        for p in Self::get_builtin_providers() {
            builtin_map.insert(p.id, p.default_models);
        }

        for element in document.select(&selector) {
            if let Some(href) = element.value().attr("href") {
                if href.starts_with("/providers/") {
                    let id = href.trim_start_matches("/providers/").to_string();
                    let name = element.text().collect::<Vec<_>>().join(" ").trim().to_string();
                    
                    if id != "models" && !id.is_empty() {
                        let default_models = builtin_map.get(&id).cloned().unwrap_or_default();
                        providers.push(ProviderInfo {
                            id,
                            name,
                            default_models,
                        });
                    }
                }
            }
        }

        // 如果主导航中没有匹配到，试着提取含有 /providers/ 的所有 <a> 标签以保证鲁棒性
        if providers.is_empty() {
            let fallback_selector = Selector::parse("a").unwrap();
            for element in document.select(&fallback_selector) {
                if let Some(href) = element.value().attr("href") {
                    if href.starts_with("/providers/") && !href.contains('#') {
                        let id = href.trim_start_matches("/providers/").to_string();
                        let name = element.text().collect::<Vec<_>>().join(" ").trim().to_string();
                        if id != "models" && !id.is_empty() && !providers.iter().any(|p: &ProviderInfo| p.id == id) {
                            let default_models = builtin_map.get(&id).cloned().unwrap_or_default();
                            providers.push(ProviderInfo {
                                id,
                                name,
                                default_models,
                            });
                        }
                    }
                }
            }
        }

        providers
    }

    /// 执行 Provider 页面拉取并解析
    pub async fn fetch_providers() -> Result<Vec<ProviderInfo>, String> {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(5))
            .build()
            .map_err(|e| e.to_string())?;

        let res = client.get("https://docs.openclaw.ai/providers")
            .send()
            .await;

        match res {
            Ok(response) => {
                if response.status().is_success() {
                    let body = response.text().await.map_err(|e| e.to_string())?;
                    let parsed = Self::parse_providers_html(&body);
                    if !parsed.is_empty() {
                        return Ok(parsed);
                    }
                }
                Ok(Self::get_builtin_providers())
            }
            Err(_) => {
                Ok(Self::get_builtin_providers())
            }
        }
    }

    /// 拉取自定义订阅 Endpoint 的模型列表 (支持传入 API Key 进行 Bearer 鉴权)
    pub async fn fetch_custom_endpoint_models(url: &str, api_key: Option<&str>) -> Result<Vec<String>, String> {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(8))
            .build()
            .map_err(|e| e.to_string())?;

        let mut req = client.get(url);
        if let Some(key) = api_key {
            if !key.is_empty() {
                req = req.header("Authorization", format!("Bearer {}", key));
            }
        }

        let res = req.send()
            .await
            .map_err(|e| format!("Network request failed: {}", e))?;

        // 先检查 HTTP 状态码，非 2xx 返回有意义的错误信息
        let status = res.status();
        let body = res.text().await.map_err(|e| e.to_string())?;

        if !status.is_success() {
            // 截取 body 前 300 字符，避免错误信息过长
            let snippet = if body.len() > 300 { &body[..300] } else { &body };
            return Err(format!("HTTP {} {}: {}", status.as_u16(), status.canonical_reason().unwrap_or(""), snippet));
        }

        // 1. 尝试解析为 OpenAI 标准格式 {"data": [{"id": "model-1"}]}
        if let Ok(openai_res) = serde_json::from_str::<OpenAiModelsResponse>(&body) {
            return Ok(openai_res.data.into_iter().map(|d| d.id).collect());
        }

        // 2. 尝试解析为 {"models": [...]} 格式
        if let Ok(custom_res) = serde_json::from_str::<CustomModelsResponse>(&body) {
            return Ok(custom_res.models);
        }

        // 3. 尝试解析为纯 JSON 字符串数组格式
        if let Ok(arr_res) = serde_json::from_str::<Vec<String>>(&body) {
            return Ok(arr_res);
        }

        Err(format!(
            "Failed to parse endpoint response. Status: {}. Body snippet: {}",
            status.as_u16(),
            if body.len() > 200 { &body[..200] } else { &body }
        ))
    }

    /// 校验模型的连通性 (连接性/可用性检查)
    pub async fn validate_connectivity(
        base_url: &str,
        api_key: &str,
        model_id: &str,
    ) -> Result<u128, String> {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(10))
            .build()
            .map_err(|e| e.to_string())?;

        let mut url = base_url.trim_end_matches('/').to_string();
        if !url.ends_with("/v1") && !url.contains("/v1/") {
            url = format!("{}/v1", url);
        }

        // 优先请求 /v1/models 检测
        let test_url = format!("{}/models", url);
        let start = std::time::Instant::now();
        let mut req = client.get(&test_url);
        if !api_key.is_empty() {
            req = req.header("Authorization", format!("Bearer {}", api_key));
        }

        if let Ok(response) = req.send().await {
            if response.status().is_success() {
                return Ok(start.elapsed().as_millis());
            }
        }

        // 回退到 /v1/chat/completions 检测
        let chat_url = format!("{}/chat/completions", url);
        let start = std::time::Instant::now();
        let body = serde_json::json!({
            "model": model_id,
            "messages": [{"role": "user", "content": "ping"}],
            "max_tokens": 1
        });

        let mut req = client.post(&chat_url).json(&body);
        if !api_key.is_empty() {
            req = req.header("Authorization", format!("Bearer {}", api_key));
        }

        let res = req.send().await
            .map_err(|e| format!("Connection failed: {}", e))?;

        if res.status().is_success() {
            Ok(start.elapsed().as_millis())
        } else {
            let status = res.status();
            let err_body = res.text().await.unwrap_or_default();
            Err(format!("API returned error status: {}. Response: {}", status, err_body))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_providers_html() {
        let html_content = r#"
            <html>
            <body>
            <aside class="sidebar">
                <nav>
                    <section class="nav-section">
                        <h2>Providers</h2>
                        <a class="nav-link" href="/providers/openai">OpenAI (API + Codex)</a>
                        <a class="nav-link" href="/providers/anthropic">Anthropic (API + Claude CLI)</a>
                        <a class="nav-link" href="/providers/google">Google (Gemini)</a>
                    </section>
                </nav>
            </aside>
            </body>
            </html>
        "#;
        
        let providers = ScraperManager::parse_providers_html(html_content);
        assert_eq!(providers.len(), 3);
        
        assert_eq!(providers[0].id, "openai");
        assert_eq!(providers[0].name, "OpenAI (API + Codex)");
        
        assert_eq!(providers[1].id, "anthropic");
        assert_eq!(providers[1].name, "Anthropic (API + Claude CLI)");
        
        assert_eq!(providers[2].id, "google");
        assert_eq!(providers[2].name, "Google (Gemini)");
    }

    #[test]
    fn test_builtin_providers_fallback() {
        let builtins = ScraperManager::get_builtin_providers();
        assert!(!builtins.is_empty(), "Builtin database should not be empty");
        
        let openai = builtins.iter().find(|p| p.id == "openai").expect("Should have OpenAI");
        assert!(openai.default_models.contains(&"gpt-4o".to_string()));
    }
}
