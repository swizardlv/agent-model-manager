use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::io::{BufRead, BufReader};
use sysinfo::System;

pub struct ProcessManager {
    child: Mutex<Option<Child>>,
    logs_child: Mutex<Option<Child>>,
    pub binary_path: String,
    pub logs: Arc<Mutex<Vec<String>>>,
}

impl ProcessManager {
    pub fn new(binary_path: &str) -> Self {
        Self {
            child: Mutex::new(None),
            logs_child: Mutex::new(None),
            binary_path: binary_path.to_string(),
            logs: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// 启动 OpenClaw 进程并异步捕获日志流
    pub fn start(&mut self) -> Result<u32, String> {
        if self.is_running() {
            return Err("Process is already running".to_string());
        }

        // 解析可执行文件名
        let mut parts = self.binary_path.split_whitespace();
        let program = parts.next().ok_or_else(|| "Empty binary path".to_string())?;
        let is_openclaw = program.contains("openclaw");

        if is_openclaw {
            // 1. 生产环境：使用系统服务原生启动命令 openclaw gateway start (通过 shell 封装执行)
            let mut cmd = if cfg!(windows) {
                let mut c = Command::new("cmd");
                c.arg("/C").arg(format!("\"{}\" gateway start", program));
                c
            } else {
                let mut c = Command::new("sh");
                c.arg("-c").arg(format!("\"{}\" gateway start", program));
                c
            };

            let status = cmd.status().map_err(|e| {
                format!("无法执行启动服务命令: {}", e)
            })?;
            
            if !status.success() {
                return Err("执行 openclaw gateway start 失败。请检查服务是否已通过 'openclaw gateway install' 正确安装。".to_string());
            }

            if let Ok(mut guard) = self.logs.lock() {
                guard.clear();
                guard.push("[SYSTEM] 成功发送启动网关守护进程命令。正在连接日志流...".to_string());
            }

            return Ok(1); // 成功返回虚拟的 PID
        } else {
            // 2. 测试或 Mock 环境：保持前台 spawn，以便捕获输出进行 lifecycle 验证
            let args: Vec<String> = parts.map(|s| s.to_string()).collect();
            let mut child = Command::new(program)
                .args(&args)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .map_err(|e| format!("无法启动进程: {}", e))?;

            let pid = child.id();
            
            let stdout = child.stdout.take();
            let logs_clone_stdout = self.logs.clone();
            if let Some(out) = stdout {
                std::thread::spawn(move || {
                    let reader = BufReader::new(out);
                    for line in reader.lines() {
                        if let Ok(line_str) = line {
                            let mut guard = logs_clone_stdout.lock().unwrap();
                            guard.push(format!("[OUT] {}", line_str));
                            if guard.len() > 200 {
                                guard.remove(0);
                            }
                        } else {
                            break;
                        }
                    }
                });
            }

            let stderr = child.stderr.take();
            let logs_clone_stderr = self.logs.clone();
            if let Some(err) = stderr {
                std::thread::spawn(move || {
                    let reader = BufReader::new(err);
                    for line in reader.lines() {
                        if let Ok(line_str) = line {
                            let mut guard = logs_clone_stderr.lock().unwrap();
                            guard.push(format!("[ERR] {}", line_str));
                            if guard.len() > 200 {
                                guard.remove(0);
                            }
                        } else {
                            break;
                        }
                    }
                });
            }

            if let Ok(mut guard) = self.child.lock() {
                *guard = Some(child);
            } else {
                return Err("Lock poisoned".to_string());
            }

            if let Ok(mut guard) = self.logs.lock() {
                guard.clear();
                guard.push(format!("[SYSTEM] 进程启动成功，PID: {}", pid));
            }

            return Ok(pid);
        }
    }

    /// 自动监测并维持 openclaw logs --follow 后台子进程
    /// 如果外部进程在运行而并非客户端启动，我们会挂载 logs --follow，确保日志能被完美抓取！
    pub fn ensure_logs_follow_running(&self) {
        let is_gateway_running = self.is_running();
        let mut logs_child_guard = self.logs_child.lock().unwrap();

        // 只有当网关处于运行状态，且不是我们客户端直接拉起的子进程时，才需要 logs --follow
        let is_external = if let Ok(guard) = self.child.lock() {
            guard.is_none()
        } else {
            true
        };

        let mut parts = self.binary_path.split_whitespace();
        let program = parts.next().unwrap_or("openclaw");
        let is_openclaw = program.contains("openclaw");
        let is_hermes = program.contains("hermes");

        if is_gateway_running {
            if is_openclaw && is_external {
                if logs_child_guard.is_none() {
                    // 启动 openclaw logs --follow (通过 shell 封装执行)
                    let mut cmd = if cfg!(windows) {
                        let mut c = Command::new("cmd");
                        c.arg("/C").arg(format!("\"{}\" logs --follow", program));
                        c
                    } else {
                        let mut c = Command::new("sh");
                        c.arg("-c").arg(format!("\"{}\" logs --follow", program));
                        c
                    };

                    if let Ok(mut l_child) = cmd
                        .stdout(Stdio::piped())
                        .stderr(Stdio::piped())
                        .spawn()
                    {
                        let stdout = l_child.stdout.take();
                        let logs_clone = self.logs.clone();
                        if let Some(out) = stdout {
                            std::thread::spawn(move || {
                                let reader = BufReader::new(out);
                                for line in reader.lines() {
                                    if let Ok(line_str) = line {
                                        let mut guard = logs_clone.lock().unwrap();
                                        guard.push(format!("[OUT] {}", line_str));
                                        if guard.len() > 200 {
                                            guard.remove(0);
                                        }
                                    } else {
                                        break;
                                    }
                                }
                            });
                        }
                        *logs_child_guard = Some(l_child);
                    }
                } else {
                    // 检查 logs 子进程自身是否已异常退出，如果是则释放以便下次重建
                    let mut is_dead = false;
                    if let Some(ref mut l_child) = *logs_child_guard {
                        if let Ok(Some(_)) = l_child.try_wait() {
                            is_dead = true;
                        }
                    }
                    if is_dead {
                        *logs_child_guard = None;
                    }
                }
            } else if is_hermes {
                // 读取 ~/.hermes/logs/gateway.log 并更新到 self.logs
                let home = dirs::home_dir().unwrap_or_else(|| std::path::PathBuf::from("."));
                let log_path = home.join(".hermes").join("logs").join("gateway.log");
                if log_path.exists() {
                    if let Ok(content) = std::fs::read_to_string(&log_path) {
                        let lines: Vec<String> = content.lines().map(|s| s.to_string()).collect();
                        let start = if lines.len() > 200 { lines.len() - 200 } else { 0 };
                        if let Ok(mut guard) = self.logs.lock() {
                            guard.clear();
                            for line in &lines[start..] {
                                guard.push(line.clone());
                            }
                        }
                    }
                }
            }
        } else {
            // 如果网关未在运行，或者本客户端已经持有了主子进程句柄，则释放外部 logs --follow 子进程
            if let Some(mut l_child) = logs_child_guard.take() {
                let _ = l_child.kill();
                let _ = l_child.wait();
            }
        }
    }

    /// 终止当前由我们启动的子进程，或系统中的 openclaw/hermes 进程
    pub fn stop(&mut self) -> Result<(), String> {
        let mut parts = self.binary_path.split_whitespace();
        let program = parts.next().unwrap_or("openclaw");
        let is_openclaw = program.contains("openclaw");
        let is_hermes = program.contains("hermes");

        if is_openclaw {
            // 1. 生产环境：使用系统服务原生停止命令 openclaw gateway stop (通过 shell 封装执行)
            let mut cmd = if cfg!(windows) {
                let mut c = Command::new("cmd");
                c.arg("/C").arg(format!("\"{}\" gateway stop", program));
                c
            } else {
                let mut c = Command::new("sh");
                c.arg("-c").arg(format!("\"{}\" gateway stop", program));
                c
            };
            let _ = cmd.status();
        } else {
            // 2. 测试环境：杀掉由我们直接管理的子进程
            if let Ok(mut guard) = self.child.lock() {
                if let Some(mut child) = guard.take() {
                    let _ = child.kill();
                    let _ = child.wait();
                }
            }
        }

        // 3. 杀掉用于 follow 外部日志的子进程
        if let Ok(mut guard) = self.logs_child.lock() {
            if let Some(mut l_child) = guard.take() {
                let _ = l_child.kill();
                let _ = l_child.wait();
            }
        }

        // 4. 使用 sysinfo 作为兜底，寻找系统中所有含有 "openclaw" 或 "hermes" 的残留进程进行清理
        let mut sys = System::new_all();
        sys.refresh_all();

        let search_pattern = if is_hermes { "hermes" } else { "openclaw" };

        for (_pid, process) in sys.processes() {
            let name = process.name().to_lowercase();
            let has_pattern = name.contains(search_pattern) || process.cmd().iter().any(|arg| arg.to_lowercase().contains(search_pattern));
            if has_pattern {
                let _ = process.kill();
            }
        }

        if let Ok(mut guard) = self.logs.lock() {
            guard.push("[SYSTEM] 网关守护进程已被停止。".to_string());
        }

        Ok(())
    }

    /// 执行 Hot-Restart
    pub fn hot_restart(&mut self) -> Result<u32, String> {
        let mut parts = self.binary_path.split_whitespace();
        let program = parts.next().unwrap_or("openclaw");
        let is_openclaw = program.contains("openclaw");

        if is_openclaw {
            // 1. 生产环境：执行系统服务原生重启命令 openclaw gateway restart (通过 shell 封装执行)
            let mut cmd = if cfg!(windows) {
                let mut c = Command::new("cmd");
                c.arg("/C").arg(format!("\"{}\" gateway restart", program));
                c
            } else {
                let mut c = Command::new("sh");
                c.arg("-c").arg(format!("\"{}\" gateway restart", program));
                c
            };

            let status = cmd.status().map_err(|e| format!("无法执行重启服务命令: {}", e))?;
            
            if !status.success() {
                return Err("执行 openclaw gateway restart 失败。".to_string());
            }

            if let Ok(mut guard) = self.logs.lock() {
                guard.push("[SYSTEM] 已成功发送重启网关服务命令。".to_string());
            }

            return Ok(1);
        } else {
            // 2. 测试环境：调用 stop 和 start
            self.stop()?;
            std::thread::sleep(std::time::Duration::from_millis(300));
            self.start()
        }
    }

    /// 检查进程是否处于运行中
    pub fn is_running(&self) -> bool {
        // 首先检查本地的子进程 (测试环境用)
        if let Ok(mut guard) = self.child.lock() {
            if let Some(ref mut child) = *guard {
                if let Ok(None) = child.try_wait() {
                    return true;
                }
            }
        }

        // 使用 sysinfo 检索系统中是否存在名为 "openclaw"/"hermes" 或是跟 binary_path 程序名匹配的进程
        let mut parts = self.binary_path.split_whitespace();
        let program = parts.next().unwrap_or("openclaw").to_lowercase();
        let is_openclaw = program.contains("openclaw");
        let is_hermes = program.contains("hermes");

        if is_openclaw || is_hermes {
            let sys = System::new_all();

            for (_pid, process) in sys.processes() {
                let name_lower = process.name().to_lowercase();
                let cmd = process.cmd();

                // 排除当前管理软件本身
                if name_lower.contains("agent-model-manager") || cmd.iter().any(|arg| arg.to_lowercase().contains("agent-model-manager")) {
                    continue;
                }

                // 排除日志跟踪、状态查询等非 Gateway 节点服务从属/CLI辅助进程
                let is_auxiliary = name_lower.contains("openclaw-logs") || cmd.iter().any(|arg| {
                    let arg_lower = arg.to_lowercase();
                    arg_lower.contains("logs") || arg_lower == "--follow" || arg_lower == "status"
                });

                if is_auxiliary {
                    continue;
                }
                
                let is_match = if is_hermes {
                    name_lower.contains("hermes") || name_lower.contains("hermes_agent") || name_lower.contains("hermes-agent") ||
                    cmd.iter().any(|arg| {
                        let arg_lower = arg.to_lowercase();
                        arg_lower.contains("hermes") || arg_lower.contains("hermes_agent") || arg_lower.contains("hermes-agent")
                    })
                } else {
                    name_lower.contains("openclaw") ||
                    cmd.iter().any(|arg| arg.to_lowercase().contains("openclaw"))
                };

                if is_match || name_lower == program || program.ends_with(&format!("/{}", name_lower)) {
                    return true;
                }
            }
        }

        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    use std::thread;

    #[test]
    fn test_process_lifecycle_with_mock_command() {
        let mock_cmd = if cfg!(windows) {
            "ping -n 10 127.0.0.1"
        } else {
            "sleep 10"
        };

        let mut manager = ProcessManager::new(mock_cmd);
        assert!(!manager.is_running());

        // 1. 启动
        let pid = manager.start();
        assert!(pid.is_ok(), "Process should start successfully");
        let pid_val = pid.unwrap();
        assert!(pid_val > 0);
        assert!(manager.is_running());

        thread::sleep(Duration::from_millis(100));

        // 2. 热重启
        let new_pid = manager.hot_restart();
        assert!(new_pid.is_ok(), "Hot restart should succeed");
        let new_pid_val = new_pid.unwrap();
        assert!(new_pid_val > 0);
        assert_ne!(pid_val, new_pid_val, "Restarted process should have a new PID");
        assert!(manager.is_running());

        // 3. 停止
        manager.stop().unwrap();
        assert!(!manager.is_running(), "Process should be stopped");
    }
}
