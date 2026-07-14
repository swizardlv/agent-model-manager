use std::path::{Path, PathBuf};
use std::fs;
use std::process::Command;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UpdateInfo {
    pub has_update: bool,
    pub current_version: String,
    pub latest_version: String,
    pub body: String,
    pub download_url: Option<String>,
}

fn get_current_app_bundle_path() -> Option<PathBuf> {
    if let Ok(exe_path) = std::env::current_exe() {
        let mut path = exe_path;
        while let Some(parent) = path.parent() {
            if let Some(ext) = path.extension() {
                if ext == "app" {
                    return Some(path);
                }
            }
            path = parent.to_path_buf();
        }
    }
    None
}

// 简单的语义化版本号比对 (SemVer)，支持 "v1.2.3" 或 "1.2.3"
fn is_newer_version(current: &str, latest: &str) -> bool {
    let clean_v = |v: &str| v.trim_start_matches('v').trim_start_matches('V').to_string();
    let c_clean = clean_v(current);
    let l_clean = clean_v(latest);
    
    let c_parts: Vec<u32> = c_clean.split('.').filter_map(|s| s.parse().ok()).collect();
    let l_parts: Vec<u32> = l_clean.split('.').filter_map(|s| s.parse().ok()).collect();
    
    for i in 0..std::cmp::max(c_parts.len(), l_parts.len()) {
        let c_num = *c_parts.get(i).unwrap_or(&0);
        let l_num = *l_parts.get(i).unwrap_or(&0);
        if l_num > c_num {
            return true;
        } else if c_num > l_num {
            return false;
        }
    }
    false
}

#[tauri::command]
pub async fn check_for_update_cmd(app: tauri::AppHandle) -> Result<UpdateInfo, String> {
    let current_version = app.package_info().version.to_string();
    
    let client = reqwest::Client::new();
    let url = "https://api.github.com/repos/swizardlv/agent-model-manager/releases/latest";
    
    let resp = client.get(url)
        .header("User-Agent", "agent-model-manager-updater")
        .send()
        .await
        .map_err(|e| format!("Failed to send update request: {}", e))?;
        
    if !resp.status().is_success() {
        return Err(format!("GitHub API returned error status: {}", resp.status()));
    }
    
    let val: serde_json::Value = resp.json()
        .await
        .map_err(|e| format!("Failed to parse release JSON: {}", e))?;
        
    let latest_version = val.get("tag_name")
        .and_then(|t| t.as_str())
        .unwrap_or("")
        .to_string();
        
    let body = val.get("body")
        .and_then(|b| b.as_str())
        .unwrap_or("")
        .to_string();
        
    let mut download_url = None;
    if let Some(assets) = val.get("assets").and_then(|a| a.as_array()) {
        for asset in assets {
            if let Some(name) = asset.get("name").and_then(|n| n.as_str()) {
                if name.ends_with(".app.tar.gz") || name.ends_with(".tar.gz") {
                    if let Some(url) = asset.get("browser_download_url").and_then(|u| u.as_str()) {
                        download_url = Some(url.to_string());
                        break;
                    }
                }
            }
        }
        // 如果没有找到 tar.gz 格式的，退回到查找 dmg 文件
        if download_url.is_none() {
            for asset in assets {
                if let Some(name) = asset.get("name").and_then(|n| n.as_str()) {
                    if name.ends_with(".dmg") {
                        if let Some(url) = asset.get("browser_download_url").and_then(|u| u.as_str()) {
                            download_url = Some(url.to_string());
                            break;
                        }
                    }
                }
            }
        }
    }
    
    let has_update = is_newer_version(&current_version, &latest_version);
    
    Ok(UpdateInfo {
        has_update,
        current_version,
        latest_version,
        body,
        download_url,
    })
}

#[tauri::command]
pub async fn install_update_cmd(download_url: String) -> Result<(), String> {
    let app_path = get_current_app_bundle_path();
    if app_path.is_none() {
        return Err("当前运行在非打包开发环境中，无法执行就地脚本升级".to_string());
    }
    let current_app_dir = app_path.unwrap();
    
    // 临时工作目录
    let temp_dir = Path::new("/tmp/agent-model-manager-update");
    if temp_dir.exists() {
        let _ = fs::remove_dir_all(temp_dir);
    }
    fs::create_dir_all(temp_dir).map_err(|e| format!("无法创建临时文件夹: {}", e))?;
    
    let archive_path = temp_dir.join("update.tar.gz");
    
    // 1. 下载新版压缩包
    let client = reqwest::Client::new();
    let resp = client.get(&download_url)
        .header("User-Agent", "agent-model-manager-updater")
        .send()
        .await
        .map_err(|e| format!("下载更新失败: {}", e))?;
        
    if !resp.status().is_success() {
        return Err(format!("下载请求返回异常状态码: {}", resp.status()));
    }
    
    let bytes = resp.bytes()
        .await
        .map_err(|e| format!("读取下载数据失败: {}", e))?;
        
    fs::write(&archive_path, bytes).map_err(|e| format!("无法保存压缩包: {}", e))?;
    
    // 2. 写入自动解压与覆盖升级脚本
    let script_path = temp_dir.join("install.sh");
    let script_content = format!(
        r#"#!/bin/bash
# 等待父应用进程彻底关闭
sleep 2

cd /tmp/agent-model-manager-update

# 解压升级包
tar -xzf update.tar.gz

# 查找解压出的 .app 文件夹名称
new_app=$(find . -maxdepth 1 -name "*.app" | head -n 1)

if [ -n "$new_app" ]; then
    # 物理覆盖原应用
    rm -rf "{current_app_path}"
    cp -R "$new_app" "{current_app_path}"
    
    # 重新拉起应用新版本
    open "{current_app_path}"
fi

# 清理痕迹
rm -rf /tmp/agent-model-manager-update
"#,
        current_app_path = current_app_dir.to_string_lossy()
    );
    
    fs::write(&script_path, script_content).map_err(|e| format!("无法写入升级脚本: {}", e))?;
    
    // 3. 赋予可执行权限
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = fs::metadata(&script_path).map_err(|e| e.to_string())?.permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&script_path, perms).map_err(|e| e.to_string())?;
    }
    
    // 4. 异步执行脚本并立即退出
    Command::new("sh")
        .arg("-c")
        .arg("nohup /tmp/agent-model-manager-update/install.sh >/dev/null 2>&1 &")
        .spawn()
        .map_err(|e| format!("无法执行升级脚本: {}", e))?;
        
    std::process::exit(0);
}
