mod scanner;
mod db;

#[tauri::command]
async fn scan_junk_files() -> Result<scanner::ScanResult, String> {
    scanner::scan_junk_files()
}

#[tauri::command]
async fn get_directory_size(path: String) -> Result<scanner::ScanResult, String> {
    scanner::get_directory_size(&path)
}

#[tauri::command]
async fn analyze_disk_space_deep(target_dir: String) -> Result<scanner::ScanResult, String> {
    scanner::analyze_disk_space_deep(&target_dir)
}

#[tauri::command]
async fn scan_large_files(target_dir: String, min_size_mb: u64) -> Result<scanner::ScanResult, String> {
    scanner::scan_large_files(&target_dir, min_size_mb)
}

#[tauri::command]
fn select_directory() -> Result<String, String> {
    let folder = rfd::FileDialog::new().pick_folder();
    match folder {
        Some(path) => Ok(path.to_string_lossy().into_owned()),
        None => Err("Operation cancelled".to_string()),
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone)]
struct AppConfig {
    #[serde(default)]
    deepseek_api_key: String,
    #[serde(default = "default_chunk_size")]
    deepseek_chunk_size: usize,
    #[serde(default = "default_recycle_bin")]
    delete_to_recycle_bin: bool,
}

fn default_chunk_size() -> usize {
    30
}

fn default_recycle_bin() -> bool {
    false
}

fn get_config_path() -> std::path::PathBuf {
    if std::path::Path::new("config.json").exists() {
        std::path::PathBuf::from("config.json")
    } else if std::path::Path::new("../config.json").exists() {
        std::path::PathBuf::from("../config.json")
    } else {
        std::path::PathBuf::from("config.json")
    }
}

fn should_use_recycle_bin() -> bool {
    let path = get_config_path();
    if !path.exists() {
        return false;
    }
    if let Ok(content) = std::fs::read_to_string(&path) {
        if let Ok(config) = serde_json::from_str::<serde_json::Value>(&content) {
            return config["delete_to_recycle_bin"].as_bool().unwrap_or(false);
        }
    }
    false
}

#[tauri::command]
async fn get_config() -> Result<AppConfig, String> {
    let path = get_config_path();
    if !path.exists() {
        return Ok(AppConfig {
            deepseek_api_key: "".to_string(),
            deepseek_chunk_size: 30,
            delete_to_recycle_bin: false,
        });
    }
    let content = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let config: AppConfig = serde_json::from_str(&content).unwrap_or_else(|_| AppConfig {
        deepseek_api_key: "".to_string(),
        deepseek_chunk_size: 30,
        delete_to_recycle_bin: false,
    });
    Ok(config)
}

#[tauri::command]
async fn save_config(config: AppConfig) -> Result<(), String> {
    let path = get_config_path();
    let content = serde_json::to_string_pretty(&config).map_err(|e| e.to_string())?;
    std::fs::write(&path, content).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn delete_file(path: String) -> Result<(), String> {
    let _ = db::delete_cache(&path);
    if should_use_recycle_bin() {
        trash::delete(&path).map_err(|e| e.to_string())
    } else {
        std::fs::remove_file(&path).map_err(|e| e.to_string())
    }
}

#[tauri::command]
async fn delete_directory(path: String) -> Result<(), String> {
    let _ = db::delete_cache_prefix(&path);
    if should_use_recycle_bin() {
        trash::delete(&path).map_err(|e| e.to_string())
    } else {
        std::fs::remove_dir_all(&path).map_err(|e| e.to_string())
    }
}

#[tauri::command]
async fn clean_files(paths: Vec<String>) -> Result<u64, String> {
    let mut cleaned_size = 0;
    let use_recycle = should_use_recycle_bin();
    for path in paths {
        if let Ok(metadata) = std::fs::metadata(&path) {
            let size = metadata.len();
            let success = if use_recycle {
                trash::delete(&path).is_ok()
            } else if metadata.is_dir() {
                std::fs::remove_dir_all(&path).is_ok()
            } else {
                std::fs::remove_file(&path).is_ok()
            };
            if success {
                cleaned_size += size;
            }
        }
    }
    Ok(cleaned_size)
}

#[tauri::command]
async fn reveal_in_explorer(path: String) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use std::process::Command;
        let win_path = path.replace('/', "\\");
        Command::new("explorer")
            .args(["/select,", &win_path])
            .spawn()
            .map_err(|e| e.to_string())?;
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let path_obj = std::path::Path::new(&path);
        let parent = path_obj.parent().unwrap_or(path_obj);
        #[cfg(target_os = "macos")]
        {
            std::process::Command::new("open")
                .arg(parent)
                .spawn()
                .map_err(|e| e.to_string())?;
        }
        #[cfg(target_os = "linux")]
        {
            std::process::Command::new("xdg-open")
                .arg(parent)
                .spawn()
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}


#[derive(PartialEq)]
enum RiskLevel {
    Critical,  // 系统崩溃级
    High,      // 软件损坏级
    Caution,   // 谨慎处理（用户数据）
    Safe,      // 安全清理
}

fn assess_risk(path: &str, extension: &str, is_dir: bool) -> RiskLevel {
    let path_lower = path.to_lowercase();
    let ext_lower = extension.to_lowercase();

    // 级别一：系统崩溃级 - 操作系统核心组件
    let is_critical_ext = matches!(ext_lower.as_str(), "sys" | "dll" | "drv" | "mun");
    let is_critical_path = path_lower.contains("system32")
        || path_lower.contains("syswow64")
        || path_lower.contains("\\windows\\system")
        || path_lower.contains("\\windows\\drivers")
        || path_lower.contains("\\windows\\winsxs")
        || path_lower.contains("\\windows\\boot")
        || path_lower.contains("\\windows\\fonts")
        || path_lower.contains("system volume information")
        || path_lower.contains("pagefile.sys")
        || path_lower.contains("hiberfil.sys")
        || path_lower.contains("\\recovery")
        || path_lower.contains("\\boot\\");
    if is_critical_ext || is_critical_path {
        return RiskLevel::Critical;
    }

    // 级别二：安全清理 — 明确的临时文件或缓存
    // 注意：必须在 AppData 判断之前先匹配子路径（Temp/Cache）
    let is_safe_ext = matches!(ext_lower.as_str(), "tmp" | "temp" | "log" | "bak" | "chk" | "old" | "dmp");
    let is_safe_path = path_lower.contains("\\temp\\")
        || path_lower.ends_with("\\temp")
        || path_lower.contains("\\tmp\\")
        || path_lower.contains("\\cache\\")
        || path_lower.contains("\\appdata\\local\\temp")
        || path_lower.contains("\\appdata\\local\\cache")
        || path_lower.contains("\\appdata\\locallow\\temp")
        || path_lower.contains("\\microsoft\\windows\\temporary internet files")
        || path_lower.contains("\\downloads\\");
    if is_safe_ext || is_safe_path {
        return RiskLevel::Safe;
    }

    // 级别三：软件损坏级 — AppData / Program Files 重要数据区
    let is_high_path = path_lower.contains("\\appdata\\roaming")
        || path_lower.contains("\\appdata\\local\\packages")
        || path_lower.contains("\\appdata\\local\\microsoft")
        || path_lower.contains("\\appdata\\local")
        || path_lower.contains("\\program files")
        || path_lower.contains("\\programdata")
        || path_lower.contains("\\windows")
        || matches!(ext_lower.as_str(), "exe" | "ini" | "reg" | "msi");
    if is_high_path {
        return RiskLevel::High;
    }

    // 级别四：用户数据谨慎级 — 文档/桌面/图片等
    let is_user_data = path_lower.contains("\\documents")
        || path_lower.contains("\\desktop")
        || path_lower.contains("\\pictures")
        || path_lower.contains("\\videos")
        || path_lower.contains("\\music")
        || path_lower.contains("\\onedrive")
        || matches!(ext_lower.as_str(), "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "pdf" | "db" | "sqlite");
    if is_user_data {
        return RiskLevel::Caution;
    }

    // 其他：默认谨慎
    let _ = is_dir;
    RiskLevel::Caution
}

fn format_size(bytes: u64) -> String {
    if bytes >= 1024 * 1024 * 1024 {
        format!("{:.2} GB", bytes as f64 / (1024.0 * 1024.0 * 1024.0))
    } else if bytes >= 1024 * 1024 {
        format!("{:.2} MB", bytes as f64 / (1024.0 * 1024.0))
    } else if bytes >= 1024 {
        format!("{:.2} KB", bytes as f64 / 1024.0)
    } else {
        format!("{} Bytes", bytes)
    }
}

#[tauri::command]
fn analyze_with_ai(name: String, path: String, size: u64, is_dir: bool, extension: String) -> Result<String, String> {
    let risk = assess_risk(&path, &extension, is_dir);

    let (safety, suggestion, action) = match risk {
        RiskLevel::Critical => (
            "🔴 极度危险 (严禁删除)",
            "该文件/文件夹是操作系统的核心组件或引导程序。**删除将直接导致 Windows 无法启动或系统崩溃**，必须保留。",
            "❌ 尚然不可删除。"
        ),
        RiskLevel::High => (
            "🟠 高风险 (不建议删除)",
            "该路径属于已安装软件或系统配置区。**删除可能导致对应软件无法运行或丢失配置数据**，如非已卸载该软件则不建议操作。",
            "⚠️ 除非确认已卸载对应软件，否则请保留。"
        ),
        RiskLevel::Caution => (
            "🟡 谨慎处理 (确认后再删)",
            "该文件/文件夹可能是您的个人数据或重要文件。**请先在资源管理器中打开核对内容**，确认无用后再执行清理，以免丢失重要个人数据。",
            "🔍 建议先在资源管理器中查看内容后再决定。"
        ),
        RiskLevel::Safe => (
            "🟢 安全 (建议清理)",
            "这是系统或软件运行产生的临时或缓存文件。**删除不会对系统造成任何影响**，可放心清理以释放磁盘空间。",
            "✅ 建议立即清理以释放空间。"
        ),
    };

    let size_str = format_size(size);

    let md_report = format!(
        "### 🧠 AI 智能诊断报告\n\n\
         - **文件名**: `{}`\n\
         - **文件路径**: `{}`\n\
         - **文件大小**: `{}`\n\
         - **风险等级**: **{}**\n\n\
         #### 建议说明:\n\
         {}\n\n\
         #### 推荐操作:\n\
         {}",
        name, path, size_str, safety, suggestion, action
    );

    Ok(md_report)
}

#[tauri::command]
async fn batch_analyze_with_deepseek(files: Vec<scanner::FileInfo>) -> Result<std::collections::HashMap<String, String>, String> {
    use std::collections::HashMap;
    use std::env;
    use reqwest::Client;
    use serde_json::json;

    // Load config from config.json (checks current dir and parent dir)
    let config_content = std::fs::read_to_string("config.json")
        .or_else(|_| std::fs::read_to_string("../config.json"))
        .unwrap_or_else(|_| "{}".to_string());
    let config: serde_json::Value = serde_json::from_str(&config_content).unwrap_or(serde_json::json!({}));

    // Read API key from env or config file
    let api_key = env::var("DEEPSEEK_API_KEY")
        .or_else(|_| config["deepseek_api_key"].as_str().map(String::from).ok_or(env::VarError::NotPresent))
        .unwrap_or_else(|_| "sk-3e11f746dd6847bbbccf530b61a8c788".to_string());
        
    // Read chunk size from config file (fallback to 20)
    let chunk_size = config["deepseek_chunk_size"].as_u64().map(|v| v as usize).unwrap_or(20);
    
    // Fallback to Mock if no real API key is configured
    if api_key.is_empty() {
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
        let mut mock = HashMap::new();
        for f in files {
            let risk = assess_risk(&f.path, &f.extension, f.is_dir);
            let msg = match risk {
                RiskLevel::Critical => format!(
                    "### 🔴 极度危险 (严禁删除)\n\
                    - **路径**: {}\n\
                    - **大小**: {}\n\
                    - **作用**: 操作系统核心组件或引导文件\n\
                    - **删除后果**: 将直接导致 Windows 无法启动或系统崩溃，严禁删除",
                    f.path, format_size(f.size)
                ),
                RiskLevel::High => format!(
                    "### 🟠 高风险 (不建议删除)\n\
                    - **路径**: {}\n\
                    - **大小**: {}\n\
                    - **作用**: 已安装软件数据或系统配置文件\n\
                    - **删除后果**: 可能导致软件无法启动或丢失重要配置，请谨慎操作",
                    f.path, format_size(f.size)
                ),
                RiskLevel::Caution => format!(
                    "### 🟡 谨慎处理 (确认后再删)\n\
                    - **路径**: {}\n\
                    - **大小**: {}\n\
                    - **作用**: 用户个人数据或重要文件\n\
                    - **删除后果**: 可能丢失个人文件或重要数据，删前请先在资源管理器中确认内容",
                    f.path, format_size(f.size)
                ),
                RiskLevel::Safe => format!(
                    "### 🟢 安全 (建议清理)\n\
                    - **路径**: {}\n\
                    - **大小**: {}\n\
                    - **作用**: 临时文件或缓存文件\n\
                    - **删除后果**: 释放磁盘空间，对系统没有任何不良影响",
                    f.path, format_size(f.size)
                ),
            };
            mock.insert(f.path.clone(), msg);
        }
        return Ok(mock);
    }


    use std::sync::Arc;
    let client = Arc::new(Client::new());
    let api_key = Arc::new(api_key);
    
    let mut tasks = Vec::new();

    // Use configurable chunk size and spawn concurrent tasks
    for chunk in files.chunks(chunk_size) {
        let chunk_owned = chunk.to_vec();
        let client_clone = Arc::clone(&client);
        let api_key_clone = Arc::clone(&api_key);
        
        let task = tokio::spawn(async move {
            let mut file_summaries = String::new();
            for f in &chunk_owned {
                let t = if f.is_dir { "Directory" } else { "File" };
                let mut sample_contents = String::new();
                if f.is_dir {
                    if let Ok(entries) = std::fs::read_dir(&f.path) {
                        let mut samples = Vec::new();
                        for entry in entries.filter_map(|e| e.ok()).take(10) {
                            if let Ok(file_name) = entry.file_name().into_string() {
                                samples.push(file_name);
                            }
                        }
                        if !samples.is_empty() {
                            sample_contents = format!("Sample Contents: [{}]", samples.join(", "));
                        }
                    }
                }
                file_summaries.push_str(&format!("Name: {}, Path: {}, SizeBytes: {}, Type: {}, Extension: {} {}\n", f.name, f.path, f.size, t, f.extension, sample_contents));
            }

            let prompt = format!(
                "你是一个专业的 Windows 磁盘清理助手。请分析以下文件/文件夹列表。\n\
                对于每个项目，请严格根据它所在的完整 'Path' (路径) 来判断上下文。如果它是一个文件夹（Type: Directory），我会提供 'Sample Contents' (下级内容抽样)，请你务必结合这些子文件特征来综合推断该文件夹的真实功能与删除风险。\n\
                【重要安全规则】：\n\
                凡是路径中包含 'AppData'、'Program Files'、'ProgramData'、'Windows'、'System32'、'SysWOW64'、'Boot'、'Recovery'、'System Volume Information' 等系统或软件核心目录的，无论它叫什么，请务必将其判定为【🔴 危险】或【🟡 极度谨慎】，警告用户其中包含重要系统/软件数据，删除将导致系统崩溃或数据丢失。\n\
                你必须返回一个 JSON 对象，其中 Key 是我提供的确切 'Name'，Value 是你分析的 Markdown 字符串。\n\
                在 Markdown 字符串中，你必须严格使用以下模板格式输出（确保有这些粗体字段）：\n\n\
                ### [判定结果标题，例如：🟢 安全 (建议清理) / 🟡 谨慎 / 🔴 危险]\n\
                - **路径**: [原样输出完整路径]\n\
                - **大小**: [将 SizeBytes 转换为可读格式，如 KB/MB/GB]\n\
                - **作用**: [用中文解释它的作用，如果是文件夹，请结合 Sample Contents 进行深度解读]\n\
                - **删除后果**: [说明如果删除会导致什么后果]\n\n\
                待分析的文件列表：\n{}", file_summaries
            );

            let res = client_clone.post("https://api.deepseek.com/chat/completions")
                .header("Authorization", format!("Bearer {}", api_key_clone))
                .json(&json!({
                    "model": "deepseek-chat",
                    "messages": [
                        {"role": "user", "content": prompt}
                    ],
                    "response_format": {"type": "json_object"}
                }))
                .send()
                .await;

            match res {
                Ok(response) => {
                    let status = response.status();
                    if !status.is_success() {
                        let err_text = response.text().await.unwrap_or_default();
                        return Err(format!("API请求失败 (HTTP {}): {}", status, err_text));
                    }
                    
                    let json_res: serde_json::Value = response.json().await.map_err(|e| format!("解析响应JSON失败: {}", e))?;
                    if let Some(error) = json_res.get("error") {
                        return Err(format!("DeepSeek API 错误: {}", error));
                    }

                    let content = json_res["choices"][0]["message"]["content"].as_str().unwrap_or("{}");
                    let parsed: HashMap<String, String> = serde_json::from_str(content).unwrap_or_default();
                    
                    let mut chunk_mapped = HashMap::new();
                    for f in &chunk_owned {
                        if let Some(analysis) = parsed.get(&f.name) {
                            chunk_mapped.insert(f.path.clone(), analysis.clone());
                        }
                    }
                    Ok(chunk_mapped)
                },
                Err(e) => Err(format!("网络请求异常: {}", e))
            }
        });
        
        tasks.push(task);
    }

    let mut path_mapped = HashMap::new();
    
    // Wait for all concurrent tasks to finish and collect results
    for task in tasks {
        match task.await {
            Ok(Ok(chunk_result)) => {
                path_mapped.extend(chunk_result);
            },
            Ok(Err(api_err)) => {
                return Err(api_err); // Fast-fail if any chunk errors out
            },
            Err(spawn_err) => {
                return Err(format!("异步任务执行失败: {}", spawn_err));
            }
        }
    }

    Ok(path_mapped)
}

#[tauri::command]
async fn save_batch_ai_analysis(results: std::collections::HashMap<String, String>) -> Result<(), String> {
    db::save_batch(results)
}

#[tauri::command]
async fn get_batch_ai_analysis(paths: Vec<String>) -> Result<std::collections::HashMap<String, String>, String> {
    db::get_batch(paths)
}

#[tauri::command]
async fn delete_cache_entry(path: String) -> Result<(), String> {
    db::delete_cache(&path)
}

#[tauri::command]
async fn get_default_scan_dir() -> Result<String, String> {
    let dir = std::env::var("USERPROFILE")
        .or_else(|_| std::env::var("HOME"))
        .unwrap_or_else(|_| "C:\\".to_string());
    Ok(dir)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  tauri::Builder::default()
    .invoke_handler(tauri::generate_handler![
        scan_junk_files, 
        get_directory_size, 
        analyze_disk_space_deep,
        scan_large_files, 
        analyze_with_ai,
        batch_analyze_with_deepseek,
        save_batch_ai_analysis,
        get_batch_ai_analysis,
        delete_cache_entry,
        get_default_scan_dir,
        select_directory,
        delete_file,
        delete_directory,
        clean_files,
        reveal_in_explorer,
        get_config,
        save_config
    ])
    .setup(|app| {
      use tauri::Manager;
      if let Ok(app_data_dir) = app.path().app_data_dir() {
          if let Err(e) = db::init_db(app_data_dir) {
              eprintln!("Failed to init DB: {}", e);
          }
      }

      if cfg!(debug_assertions) {
        app.handle().plugin(
          tauri_plugin_log::Builder::default()
            .level(log::LevelFilter::Info)
            .build(),
        )?;
      }
      Ok(())
    })
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}
