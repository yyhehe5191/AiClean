mod scanner;

#[tauri::command]
async fn scan_junk_files() -> Result<scanner::ScanResult, String> {
    scanner::scan_junk_files()
}

#[tauri::command]
async fn get_directory_size(path: String) -> Result<scanner::ScanResult, String> {
    scanner::get_directory_size(&path)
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

#[tauri::command]
async fn delete_file(path: String) -> Result<(), String> {
    std::fs::remove_file(&path).map_err(|e| e.to_string())
}

#[tauri::command]
async fn delete_directory(path: String) -> Result<(), String> {
    std::fs::remove_dir_all(&path).map_err(|e| e.to_string())
}

#[tauri::command]
async fn clean_files(paths: Vec<String>) -> Result<u64, String> {
    let mut cleaned_size = 0;
    for path in paths {
        if let Ok(metadata) = std::fs::metadata(&path) {
            let size = metadata.len();
            if std::fs::remove_file(&path).is_ok() {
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

#[tauri::command]
fn analyze_with_ai(name: String, path: String, size: u64, is_dir: bool, extension: String) -> Result<String, String> {
    let size_mb = size as f64 / 1024.0 / 1024.0;
    let size_str = if size_mb >= 1024.0 {
        format!("{:.2} GB", size_mb / 1024.0)
    } else {
        format!("{:.2} MB", size_mb)
    };
    
    let ext_lower = extension.to_lowercase();
    let is_dangerous = ext_lower == "dll" || ext_lower == "sys" || ext_lower == "ini" || path.contains("System32") || path.contains("Windows");
    
    let safety = if is_dangerous {
        "⚠️ 危险 (不建议删除)"
    } else if ext_lower == "tmp" || ext_lower == "temp" || ext_lower == "log" || ext_lower == "bak" || ext_lower == "chk" || path.contains("Temp") {
        "🟢 安全 (建议清理)"
    } else {
        "🟡 谨慎 (确认后删除)"
    };

    let suggestion = if is_dangerous {
        "该文件是系统核心组件或关键配置文件。**删除可能导致操作系统或关联软件崩溃**。除非您极其确定其用途，否则**强烈建议保留**。"
    } else if is_dir {
        "该文件夹占用空间较大。若属于已卸载软件的残留文件夹、下载目录或缓存文件夹，可以**安全清理**。若不确定，请在资源管理器中打开核对内容后再做处理。"
    } else if ext_lower == "tmp" || ext_lower == "temp" || ext_lower == "chk" {
        "这是系统或软件运行产生的临时文件。软件关闭后这些文件已无用处，**完全可以安全删除**以释放磁盘空间。"
    } else if ext_lower == "log" {
        "这是程序运行时记录的日志文件。只用于排查错误，日常使用中无任何作用，**可以直接删除**。"
    } else if ext_lower == "exe" || ext_lower == "msi" {
        "这是可执行程序或软件安装包。如果是已安装软件的安装包，**建议清理**；如果是正在运行软件的主程序（如放在桌面的软件），请务必保留。"
    } else if ext_lower == "zip" || ext_lower == "rar" || ext_lower == "7z" || ext_lower == "tar" || ext_lower == "gz" {
        "这是压缩包文件。如果该文件已经解压过，或者不需要里面的归档内容，**可以安全删除**。如果不确定，建议解压核对后清理。"
    } else if ext_lower == "mp4" || ext_lower == "mkv" || ext_lower == "avi" || ext_lower == "mov" || ext_lower == "wmv" {
        "这是视频媒体文件，占用空间较大。如果不是您需要收藏的音视频资料，**可以清理**以释放大量空间。"
    } else if ext_lower == "jpg" || ext_lower == "jpeg" || ext_lower == "png" || ext_lower == "gif" {
        "这是图片图像文件。请确认是否为您的照片或重要素材。若不是（例如临时下载的壁纸或缓存图），可以删除。"
    } else {
        "这是常见的数据或文档文件。请根据该文件存放的路径以及您的使用需求来判断是否需要保留。"
    };

    let md_report = format!(
        "### 🧠 AI 智能诊断报告\n\n\
         - **文件名**: `{}`\n\
         - **文件路径**: `{}`\n\
         - **文件大小**: `{}`\n\
         - **清理安全度**: **{}**\n\n\
         #### 建议说明:\n\
         {}\n\n\
         #### 推荐操作:\n\
         {}",
        name,
        path,
        size_str,
        safety,
        suggestion,
        if safety.contains("安全") {
            "✅ 建议立即清理以释放空间。"
        } else if safety.contains("危险") {
            "❌ 强烈建议保留，不要删除。"
        } else {
            "🔍 请在下方点击“在资源管理器中定位”确认内容后再行删除。"
        }
    );

    Ok(md_report)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  tauri::Builder::default()
    .invoke_handler(tauri::generate_handler![
        scan_junk_files, 
        get_directory_size, 
        scan_large_files, 
        analyze_with_ai,
        select_directory,
        delete_file,
        delete_directory,
        clean_files,
        reveal_in_explorer
    ])
    .setup(|app| {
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
