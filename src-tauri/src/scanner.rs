use serde::{Deserialize, Serialize};
use walkdir::WalkDir;
use std::fs;
use std::env;
use std::path::Path;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FileInfo {
    pub name: String,
    pub path: String,
    pub size: u64,
    pub is_dir: bool,
    pub extension: String,
    pub category: String, // e.g. "SystemTemp", "UserTemp", "LogFiles", "LargeFile", "Normal"
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ScanResult {
    pub files: Vec<FileInfo>,
    pub total_size: u64,
}

pub fn scan_large_files(target_dir: &str, min_size_mb: u64) -> Result<ScanResult, String> {
    let min_bytes = min_size_mb * 1024 * 1024;
    let mut files = Vec::new();
    let mut total_size = 0;

    for entry in WalkDir::new(target_dir).into_iter().filter_map(|e| e.ok()) {
        if entry.file_type().is_file() {
            if let Ok(metadata) = entry.metadata() {
                if metadata.len() >= min_bytes {
                    total_size += metadata.len();
                    let ext = entry.path().extension().unwrap_or_default().to_string_lossy().into_owned();
                    files.push(FileInfo {
                        name: entry.file_name().to_string_lossy().into_owned(),
                        path: entry.path().to_string_lossy().into_owned(),
                        size: metadata.len(),
                        is_dir: false,
                        extension: ext,
                        category: "LargeFile".to_string(),
                    });
                }
            }
        }
    }

    // 按大小降序排序
    files.sort_by(|a, b| b.size.cmp(&a.size));

    Ok(ScanResult { files, total_size })
}

pub fn get_directory_size(path: &str) -> Result<ScanResult, String> {
    let mut files = Vec::new();
    let mut total_size = 0;

    let entries = fs::read_dir(path).map_err(|e| e.to_string())?;

    for entry in entries.filter_map(|e| e.ok()) {
        let entry_path = entry.path();
        let metadata = match entry.metadata() {
            Ok(m) => m,
            Err(_) => continue,
        };

        let is_dir = metadata.is_dir();
        
        let size = if is_dir {
            // 递归计算子目录总大小
            WalkDir::new(&entry_path)
                .into_iter()
                .filter_map(|e| e.ok())
                .filter_map(|e| e.metadata().ok())
                .filter(|m| m.is_file())
                .map(|m| m.len())
                .sum()
        } else {
            metadata.len()
        };

        total_size += size;

        let ext = entry_path.extension().unwrap_or_default().to_string_lossy().into_owned();
        files.push(FileInfo {
            name: entry.file_name().to_string_lossy().into_owned(),
            path: entry_path.to_string_lossy().into_owned(),
            size,
            is_dir,
            extension: ext,
            category: if is_dir { "Directory".to_string() } else { "File".to_string() },
        });
    }

    files.sort_by(|a, b| b.size.cmp(&a.size));

    Ok(ScanResult { files, total_size })
}

pub fn scan_junk_files() -> Result<ScanResult, String> {
    let mut files = Vec::new();
    let mut total_size = 0;

    // 扫描配置：(路径, 默认类型, 最大扫描深度)
    let mut scan_configs = Vec::new();
    
    // 1. 用户临时目录
    scan_configs.push((env::temp_dir(), "UserTemp", 4));
    
    // 跨平台/Windows 特有目录
    #[cfg(target_os = "windows")]
    {
        if let Some(system_root) = env::var_os("SystemRoot") {
            let sys_root_path = Path::new(&system_root);
            
            // 2. Windows 系统临时目录 (C:\Windows\Temp)
            let win_temp = sys_root_path.join("Temp");
            if win_temp.exists() {
                scan_configs.push((win_temp, "SystemTemp", 4));
            }

            // 3. Windows 系统更新下载缓存 (C:\Windows\SoftwareDistribution\Download)
            let update_cache = sys_root_path.join("SoftwareDistribution").join("Download");
            if update_cache.exists() {
                scan_configs.push((update_cache, "SystemTemp", 4));
            }

            // 4. Windows 预读取缓存 (C:\Windows\Prefetch) - 扁平目录，深度设为 1
            let prefetch = sys_root_path.join("Prefetch");
            if prefetch.exists() {
                scan_configs.push((prefetch, "SystemTemp", 1));
            }

            // 5. Windows 系统日志 (C:\Windows\Logs)
            let win_logs = sys_root_path.join("Logs");
            if win_logs.exists() {
                scan_configs.push((win_logs, "LogFiles", 3));
            }
        }

        // 6. ProgramData (系统级缓存和日志)
        if let Some(program_data) = env::var_os("ProgramData") {
            let pd_path = Path::new(&program_data);
            
            // NVIDIA 驱动下载缓存
            let nv_downloader = pd_path.join("NVIDIA Corporation").join("Downloader");
            if nv_downloader.exists() {
                scan_configs.push((nv_downloader, "SystemTemp", 3));
            }

            // Windows 错误报告 (WER)
            let wer = pd_path.join("Microsoft").join("Windows").join("WER");
            if wer.exists() {
                scan_configs.push((wer, "LogFiles", 4));
            }
        }

        // 7. LocalAppData (用户级缓存，浏览器及显卡缓存等)
        if let Some(local_appdata) = env::var_os("LOCALAPPDATA") {
            let local_appdata_path = Path::new(&local_appdata);

            // Chrome 缓存
            let chrome_cache = local_appdata_path.join("Google").join("Chrome").join("User Data").join("Default").join("Cache");
            if chrome_cache.exists() { scan_configs.push((chrome_cache, "UserTemp", 2)); }
            let chrome_code_cache = local_appdata_path.join("Google").join("Chrome").join("User Data").join("Default").join("Code Cache");
            if chrome_code_cache.exists() { scan_configs.push((chrome_code_cache, "UserTemp", 2)); }

            // Edge 缓存
            let edge_cache = local_appdata_path.join("Microsoft").join("Edge").join("User Data").join("Default").join("Cache");
            if edge_cache.exists() { scan_configs.push((edge_cache, "UserTemp", 2)); }
            let edge_code_cache = local_appdata_path.join("Microsoft").join("Edge").join("User Data").join("Default").join("Code Cache");
            if edge_code_cache.exists() { scan_configs.push((edge_code_cache, "UserTemp", 2)); }

            // INetCache (Windows 默认网络缓存)
            let inet_cache = local_appdata_path.join("Microsoft").join("Windows").join("INetCache");
            if inet_cache.exists() { scan_configs.push((inet_cache, "UserTemp", 4)); }

            // D3DSCache / DXCache (显卡着色器缓存)
            let d3d_cache = local_appdata_path.join("D3DSCache");
            if d3d_cache.exists() { scan_configs.push((d3d_cache, "SystemTemp", 2)); }
            let nv_dxcache = local_appdata_path.join("NVIDIA").join("DXCache");
            if nv_dxcache.exists() { scan_configs.push((nv_dxcache, "SystemTemp", 2)); }
            let nv_glcache = local_appdata_path.join("NVIDIA").join("GLCache");
            if nv_glcache.exists() { scan_configs.push((nv_glcache, "SystemTemp", 2)); }
            let amd_dxcache = local_appdata_path.join("AMD").join("DxCache");
            if amd_dxcache.exists() { scan_configs.push((amd_dxcache, "SystemTemp", 2)); }

            // 用户级崩溃转储和 WER
            let crash_dumps = local_appdata_path.join("CrashDumps");
            if crash_dumps.exists() { scan_configs.push((crash_dumps, "LogFiles", 2)); }
            let user_wer = local_appdata_path.join("Microsoft").join("Windows").join("WER");
            if user_wer.exists() { scan_configs.push((user_wer, "LogFiles", 4)); }
        }

        // 8. AppData (Roaming) 常用 Electron 软件缓存
        if let Some(appdata) = env::var_os("APPDATA") {
            let appdata_path = Path::new(&appdata);

            // VS Code 缓存
            let code_cache = appdata_path.join("Code").join("Cache");
            if code_cache.exists() { scan_configs.push((code_cache, "UserTemp", 2)); }
            let code_cached_data = appdata_path.join("Code").join("CachedData");
            if code_cached_data.exists() { scan_configs.push((code_cached_data, "UserTemp", 3)); }

            // Discord 缓存
            let discord_cache = appdata_path.join("discord").join("Cache");
            if discord_cache.exists() { scan_configs.push((discord_cache, "UserTemp", 2)); }
            let discord_code_cache = appdata_path.join("discord").join("Code Cache");
            if discord_code_cache.exists() { scan_configs.push((discord_code_cache, "UserTemp", 2)); }
        }

        // 9. 回收站扫描 (C:\$Recycle.Bin)
        if let Some(system_drive) = env::var_os("SystemDrive") {
            let drive_path = Path::new(&system_drive);
            let recycle_bin = drive_path.join("$Recycle.Bin");
            if recycle_bin.exists() {
                // 深度稍微大点以防 SID 层级较多
                scan_configs.push((recycle_bin, "SystemTemp", 4));
            }
        }
    }

    // 执行扫描
    for (dir_path, default_cat, max_depth) in scan_configs {
        let walker = WalkDir::new(dir_path).max_depth(max_depth);
        for entry in walker.into_iter().filter_map(|e| e.ok()) {
            if entry.file_type().is_file() {
                if let Ok(metadata) = entry.metadata() {
                    let path = entry.path();
                    let ext = path.extension().unwrap_or_default().to_string_lossy().to_lowercase();
                    
                    // 确定类别
                    let category = if ext == "log" {
                        "LogFiles".to_string()
                    } else if default_cat == "LogFiles" {
                        "LogFiles".to_string()
                    } else if default_cat == "SystemTemp" {
                        "SystemTemp".to_string()
                    } else {
                        "UserTemp".to_string()
                    };

                    total_size += metadata.len();
                    files.push(FileInfo {
                        name: entry.file_name().to_string_lossy().into_owned(),
                        path: path.to_string_lossy().into_owned(),
                        size: metadata.len(),
                        is_dir: false,
                        extension: ext,
                        category,
                    });
                }
            }
        }
    }

    files.sort_by(|a, b| b.size.cmp(&a.size));

    Ok(ScanResult { files, total_size })
}

