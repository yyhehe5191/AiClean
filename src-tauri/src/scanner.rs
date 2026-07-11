use serde::{Deserialize, Serialize};
use walkdir::WalkDir;
use std::fs;
use std::env;
use std::path::Path;
use lazy_static::lazy_static;
use std::collections::HashMap;
use std::sync::Mutex;

lazy_static! {
    static ref DIRECTORY_SIZE_CACHE: Mutex<HashMap<String, u64>> = Mutex::new(HashMap::new());
}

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

pub fn analyze_disk_space_deep(target_dir: &str) -> Result<ScanResult, String> {
    let mut local_cache: HashMap<String, u64> = HashMap::new();
    let target_path = Path::new(target_dir);
    
    // 递归遍历并累加大小到各个层级的父目录缓存中
    for entry in WalkDir::new(target_dir).into_iter().filter_map(|e| e.ok()) {
        if entry.file_type().is_file() {
            if let Ok(metadata) = entry.metadata() {
                let size = metadata.len();
                let mut p = entry.path().parent();
                
                while let Some(parent) = p {
                    let parent_str = parent.to_string_lossy().into_owned();
                    *local_cache.entry(parent_str.clone()).or_insert(0) += size;
                    
                    if parent == target_path {
                        break;
                    }
                    p = parent.parent();
                }
            }
        }
    }
    
    // 更新全局缓存
    {
        let mut cache = DIRECTORY_SIZE_CACHE.lock().unwrap();
        *cache = local_cache;
    }

    // 缓存建好后，直接利用 `get_directory_size` 秒级返回顶层目录的数据
    get_directory_size(target_dir)
}

pub fn get_directory_size(path: &str) -> Result<ScanResult, String> {
    let mut files = Vec::new();
    let mut total_size = 0;

    let entries = fs::read_dir(path).map_err(|e| e.to_string())?;
    
    let cache = DIRECTORY_SIZE_CACHE.lock().unwrap();

    for entry in entries.filter_map(|e| e.ok()) {
        let entry_path = entry.path();
        let metadata = match entry.metadata() {
            Ok(m) => m,
            Err(_) => continue,
        };

        let is_dir = metadata.is_dir();
        let path_str = entry_path.to_string_lossy().into_owned();
        
        let size = if is_dir {
            // 直接从哈希表缓存中拿预计算好的全量子树大小，0延迟！
            *cache.get(&path_str).unwrap_or(&0)
        } else {
            metadata.len()
        };

        total_size += size;

        let ext = entry_path.extension().unwrap_or_default().to_string_lossy().into_owned();
        files.push(FileInfo {
            name: entry.file_name().to_string_lossy().into_owned(),
            path: path_str,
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
    let mut scan_configs: Vec<(std::path::PathBuf, &str, usize)> = Vec::new();
    // 空目录列表
    let mut empty_dirs: Vec<std::path::PathBuf> = Vec::new();

    // 1. 用户临时目录
    scan_configs.push((env::temp_dir(), "UserTemp", 4));

    // 跨平台/Windows 特有目录
    #[cfg(target_os = "windows")]
    {
        // ── 系统目录 (SystemRoot) ──────────────────────────────────
        if let Some(system_root) = env::var_os("SystemRoot") {
            let sys_root_path = Path::new(&system_root);

            // 系统临时目录 (C:\Windows\Temp)
            let win_temp = sys_root_path.join("Temp");
            if win_temp.exists() { scan_configs.push((win_temp, "SystemTemp", 4)); }

            // 系统更新下载缓存
            let update_cache = sys_root_path.join("SoftwareDistribution").join("Download");
            if update_cache.exists() { scan_configs.push((update_cache, "SystemTemp", 4)); }

            // Prefetch 预读缓存 (扁平，深度 1)
            let prefetch = sys_root_path.join("Prefetch");
            if prefetch.exists() { scan_configs.push((prefetch, "SystemTemp", 1)); }

            // 系统日志
            let win_logs = sys_root_path.join("Logs");
            if win_logs.exists() { scan_configs.push((win_logs, "LogFiles", 3)); }

            // 内存转储
            let memory_dmp = sys_root_path.join("MEMORY.DMP");
            if memory_dmp.exists() { scan_configs.push((memory_dmp, "LogFiles", 1)); }

            // 小型转储 (Minidump)
            let minidump = sys_root_path.join("Minidump");
            if minidump.exists() { scan_configs.push((minidump, "LogFiles", 2)); }

            // 传递优化缓存 (Delivery Optimization)
            let delivery_opt = sys_root_path
                .join("ServiceProfiles").join("NetworkService").join("AppData")
                .join("Local").join("Microsoft").join("Windows")
                .join("DeliveryOptimization").join("Cache");
            if delivery_opt.exists() { scan_configs.push((delivery_opt, "SystemTemp", 4)); }
        }

        // ── ProgramData 系统级缓存 ─────────────────────────────────
        if let Some(program_data) = env::var_os("ProgramData") {
            let pd_path = Path::new(&program_data);

            // NVIDIA 驱动下载缓存
            let nv_downloader = pd_path.join("NVIDIA Corporation").join("Downloader");
            if nv_downloader.exists() { scan_configs.push((nv_downloader, "SystemTemp", 3)); }

            // Windows 错误报告 (WER)
            let wer = pd_path.join("Microsoft").join("Windows").join("WER");
            if wer.exists() { scan_configs.push((wer, "LogFiles", 4)); }
        }

        // ── LOCALAPPDATA 用户级缓存 ────────────────────────────────
        if let Some(local_appdata) = env::var_os("LOCALAPPDATA") {
            let la = Path::new(&local_appdata);

            // ── 浏览器缓存 ──
            // Chrome
            for profile in &["Default", "Profile 1", "Profile 2", "Profile 3"] {
                let base = la.join("Google").join("Chrome").join("User Data").join(profile);
                let cache = base.join("Cache");
                let code_cache = base.join("Code Cache");
                let gpu_cache = base.join("GPUCache");
                if cache.exists() { scan_configs.push((cache, "UserTemp", 2)); }
                if code_cache.exists() { scan_configs.push((code_cache, "UserTemp", 2)); }
                if gpu_cache.exists() { scan_configs.push((gpu_cache, "UserTemp", 1)); }
            }

            // Edge
            for profile in &["Default", "Profile 1", "Profile 2"] {
                let base = la.join("Microsoft").join("Edge").join("User Data").join(profile);
                let cache = base.join("Cache");
                let code_cache = base.join("Code Cache");
                let gpu_cache = base.join("GPUCache");
                if cache.exists() { scan_configs.push((cache, "UserTemp", 2)); }
                if code_cache.exists() { scan_configs.push((code_cache, "UserTemp", 2)); }
                if gpu_cache.exists() { scan_configs.push((gpu_cache, "UserTemp", 1)); }
            }

            // Brave
            for profile in &["Default", "Profile 1"] {
                let base = la.join("BraveSoftware").join("Brave-Browser").join("User Data").join(profile);
                let cache = base.join("Cache");
                let code_cache = base.join("Code Cache");
                if cache.exists() { scan_configs.push((cache, "UserTemp", 2)); }
                if code_cache.exists() { scan_configs.push((code_cache, "UserTemp", 2)); }
            }

            // Vivaldi
            let vivaldi_cache = la.join("Vivaldi").join("User Data").join("Default").join("Cache");
            if vivaldi_cache.exists() { scan_configs.push((vivaldi_cache, "UserTemp", 2)); }

            // Opera
            let opera_cache = la.join("Opera Software").join("Opera Stable").join("Cache");
            if opera_cache.exists() { scan_configs.push((opera_cache, "UserTemp", 2)); }

            // INetCache (Windows 默认 IE/系统网络缓存)
            let inet_cache = la.join("Microsoft").join("Windows").join("INetCache");
            if inet_cache.exists() { scan_configs.push((inet_cache, "UserTemp", 4)); }

            // ── 显卡着色器缓存 ──
            let d3d_cache = la.join("D3DSCache");
            if d3d_cache.exists() { scan_configs.push((d3d_cache, "SystemTemp", 2)); }
            let nv_dxcache = la.join("NVIDIA").join("DXCache");
            if nv_dxcache.exists() { scan_configs.push((nv_dxcache, "SystemTemp", 2)); }
            let nv_glcache = la.join("NVIDIA").join("GLCache");
            if nv_glcache.exists() { scan_configs.push((nv_glcache, "SystemTemp", 2)); }
            let amd_dxcache = la.join("AMD").join("DxCache");
            if amd_dxcache.exists() { scan_configs.push((amd_dxcache, "SystemTemp", 2)); }

            // DirectX Shader Cache
            let dx_shader = la.join("Microsoft").join("DirectX Shader Cache");
            if dx_shader.exists() { scan_configs.push((dx_shader, "SystemTemp", 2)); }

            // ── 系统 UI 缓存 ──
            // 缩略图数据库 (thumbcache_*.db)
            let explorer_cache = la.join("Microsoft").join("Windows").join("Explorer");
            if explorer_cache.exists() { scan_configs.push((explorer_cache, "SystemTemp", 1)); }

            // 字体缓存
            let font_cache = la.join("Microsoft").join("Windows").join("FontCache");
            if font_cache.exists() { scan_configs.push((font_cache, "SystemTemp", 2)); }

            // 快速访问/最近文件缓存 (AutomaticDestinations / CustomDestinations)
            let recent_auto = la.join("Microsoft").join("Windows").join("Recent").join("AutomaticDestinations");
            if recent_auto.exists() { scan_configs.push((recent_auto, "UserTemp", 1)); }
            let recent_custom = la.join("Microsoft").join("Windows").join("Recent").join("CustomDestinations");
            if recent_custom.exists() { scan_configs.push((recent_custom, "UserTemp", 1)); }

            // ── 崩溃转储 ──
            let crash_dumps = la.join("CrashDumps");
            if crash_dumps.exists() { scan_configs.push((crash_dumps, "LogFiles", 2)); }
            let user_wer = la.join("Microsoft").join("Windows").join("WER");
            if user_wer.exists() { scan_configs.push((user_wer, "LogFiles", 4)); }

            // ── Electron 软件 (LocalAppData) ──
            // Spotify
            let spotify = la.join("Spotify").join("Storage");
            if spotify.exists() { scan_configs.push((spotify, "UserTemp", 3)); }

            // Steam HTML 缓存
            let steam_html = la.join("Steam").join("htmlcache");
            if steam_html.exists() { scan_configs.push((steam_html, "UserTemp", 2)); }

            // npm 包缓存 (npm >= 5 cache dir)
            let npm_cache = la.join("npm-cache");
            if npm_cache.exists() { scan_configs.push((npm_cache, "UserTemp", 6)); }

            // yarn 缓存
            let yarn_cache = la.join("Yarn").join("Cache");
            if yarn_cache.exists() { scan_configs.push((yarn_cache, "UserTemp", 6)); }

            // pip 缓存
            let pip_cache = la.join("pip").join("Cache");
            if pip_cache.exists() { scan_configs.push((pip_cache, "UserTemp", 4)); }

            // VS Code (LocalAppData 路径，electron 新版本)
            let code_la_cache = la.join("Programs").join("Microsoft VS Code").join("resources");
            // 只扫描 logs，不扫描 resources 本体
            let _ = code_la_cache; // 保留但不扫描，避免误删

            // Nuget 包缓存
            let nuget_cache = la.join("NuGet").join("Cache");
            if nuget_cache.exists() { scan_configs.push((nuget_cache, "UserTemp", 4)); }
        }

        // ── APPDATA (Roaming) ──────────────────────────────────────
        if let Some(appdata) = env::var_os("APPDATA") {
            let ap = Path::new(&appdata);

            // VS Code 缓存
            let code_cache = ap.join("Code").join("Cache");
            if code_cache.exists() { scan_configs.push((code_cache, "UserTemp", 2)); }
            let code_cached = ap.join("Code").join("CachedData");
            if code_cached.exists() { scan_configs.push((code_cached, "UserTemp", 3)); }
            let code_logs = ap.join("Code").join("logs");
            if code_logs.exists() { scan_configs.push((code_logs, "LogFiles", 3)); }

            // Discord 缓存
            let discord_cache = ap.join("discord").join("Cache");
            if discord_cache.exists() { scan_configs.push((discord_cache, "UserTemp", 2)); }
            let discord_code = ap.join("discord").join("Code Cache");
            if discord_code.exists() { scan_configs.push((discord_code, "UserTemp", 2)); }
            let discord_gpu = ap.join("discord").join("GPUCache");
            if discord_gpu.exists() { scan_configs.push((discord_gpu, "UserTemp", 1)); }

            // Slack 缓存
            let slack_cache = ap.join("Slack").join("Cache");
            if slack_cache.exists() { scan_configs.push((slack_cache, "UserTemp", 2)); }
            let slack_code = ap.join("Slack").join("Code Cache");
            if slack_code.exists() { scan_configs.push((slack_code, "UserTemp", 2)); }
            let slack_logs = ap.join("Slack").join("logs");
            if slack_logs.exists() { scan_configs.push((slack_logs, "LogFiles", 2)); }

            // Microsoft Teams (旧版)
            let teams_cache = ap.join("Microsoft").join("Teams").join("Cache");
            if teams_cache.exists() { scan_configs.push((teams_cache, "UserTemp", 2)); }
            let teams_logs = ap.join("Microsoft").join("Teams").join("logs.txt");
            if teams_logs.exists() { scan_configs.push((teams_logs, "LogFiles", 1)); }

            // Zoom 日志
            let zoom_logs = ap.join("Zoom").join("logs");
            if zoom_logs.exists() { scan_configs.push((zoom_logs, "LogFiles", 2)); }

            // WeChat 缓存
            let wechat_cache = ap.join("Tencent").join("WeChat").join("XmlResource");
            if wechat_cache.exists() { scan_configs.push((wechat_cache, "UserTemp", 3)); }

            // Firefox 缓存 (扫描所有 profile 下的 cache2)
            let firefox_profiles = ap.join("Mozilla").join("Firefox").join("Profiles");
            if firefox_profiles.exists() {
                if let Ok(profiles) = fs::read_dir(&firefox_profiles) {
                    for profile in profiles.filter_map(|e| e.ok()) {
                        let cache2 = profile.path().join("cache2");
                        let crash_reports = profile.path().join("crashes").join("submitted");
                        if cache2.exists() { scan_configs.push((cache2, "UserTemp", 3)); }
                        if crash_reports.exists() { scan_configs.push((crash_reports, "LogFiles", 2)); }
                    }
                }
            }

            // npm 全局缓存 (有些版本放在 Roaming)
            let npm_roaming = ap.join("npm-cache");
            if npm_roaming.exists() { scan_configs.push((npm_roaming, "UserTemp", 6)); }
        }

        // ── USERPROFILE 开发工具缓存 ──────────────────────────────
        if let Some(userprofile) = env::var_os("USERPROFILE") {
            let up = Path::new(&userprofile);

            // Gradle 构建缓存
            let gradle_cache = up.join(".gradle").join("caches");
            if gradle_cache.exists() { scan_configs.push((gradle_cache, "UserTemp", 5)); }

            // Go 模块缓存
            let go_mod_cache = up.join("go").join("pkg").join("mod").join("cache");
            if go_mod_cache.exists() { scan_configs.push((go_mod_cache, "UserTemp", 5)); }

            // Cargo 下载缓存（注意：只扫描 registry/cache，不扫描 registry/src 或 bin）
            let cargo_cache = up.join(".cargo").join("registry").join("cache");
            if cargo_cache.exists() { scan_configs.push((cargo_cache, "UserTemp", 4)); }

            // pip 用户级缓存 (有些版本放在 USERPROFILE)
            let pip_user = up.join("AppData").join("Local").join("pip").join("Cache");
            // 已经在 LOCALAPPDATA 扫描，此处忽略避免重复

            // pnpm store cache
            let pnpm_cache = up.join(".pnpm-store");
            if pnpm_cache.exists() { scan_configs.push((pnpm_cache, "UserTemp", 6)); }

            // .nuget 用户级包缓存
            let nuget_user = up.join(".nuget").join("packages");
            // Maven local repository cache (只扫描 .lastUpdated 失效标记文件)
            let maven_repo = up.join(".m2").join("repository");
            if maven_repo.exists() {
                // 只收集 .lastUpdated 失效标记，不删除整个 .m2
                // 此处加入 scan_configs 会扫描所有文件，所以使用更精准的过滤
                // 通过 extension 过滤在下面的执行阶段完成
                scan_configs.push((maven_repo, "UserTemp", 8));
            }
            let _ = nuget_user; // 不整体扫描，避免误删
        }

        // ── 回收站 ────────────────────────────────────────────────
        if let Some(system_drive) = env::var_os("SystemDrive") {
            let drive_path = Path::new(&system_drive);
            let recycle_bin = drive_path.join("$Recycle.Bin");
            if recycle_bin.exists() {
                scan_configs.push((recycle_bin, "SystemTemp", 4));
            }
        }
    }

    // ── 执行扫描 ──────────────────────────────────────────────────
    let mut seen_paths = std::collections::HashSet::new();

    for (dir_path, default_cat, max_depth) in &scan_configs {
        let walker = WalkDir::new(dir_path).max_depth(*max_depth);

        for entry in walker.into_iter().filter_map(|e| e.ok()) {
            let path = entry.path().to_path_buf();
            let path_str = path.to_string_lossy().into_owned();

            // 去重，防止路径重叠时同一文件被计入多次
            if !seen_paths.insert(path_str.clone()) {
                continue;
            }

            if entry.file_type().is_file() {
                if let Ok(metadata) = entry.metadata() {
                    let ext = path.extension()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_lowercase();

                    // Maven .lastUpdated 过滤：只收集失效标记文件
                    if path_str.contains(".m2") && ext != "lastupdated" {
                        continue;
                    }

                    let category = if ext == "log" || ext == "dmp" || ext == "mdmp" {
                        "LogFiles".to_string()
                    } else if *default_cat == "LogFiles" {
                        "LogFiles".to_string()
                    } else if *default_cat == "SystemTemp" {
                        "SystemTemp".to_string()
                    } else {
                        "UserTemp".to_string()
                    };

                    total_size += metadata.len();
                    files.push(FileInfo {
                        name: entry.file_name().to_string_lossy().into_owned(),
                        path: path_str,
                        size: metadata.len(),
                        is_dir: false,
                        extension: ext,
                        category,
                    });
                }
            } else if entry.file_type().is_dir() && entry.depth() > 0 {
                // 检测空目录
                let is_empty = fs::read_dir(&path)
                    .map(|mut d| d.next().is_none())
                    .unwrap_or(false);
                if is_empty {
                    empty_dirs.push(path);
                }
            }
        }
    }

    // ── 将空目录作为一种特殊条目加入结果 ─────────────────────────
    let mut added_empty_dirs = std::collections::HashSet::new();
    for dir_path in empty_dirs {
        let path_str = dir_path.to_string_lossy().into_owned();
        if !added_empty_dirs.insert(path_str.clone()) {
            continue;
        }
        files.push(FileInfo {
            name: dir_path.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
            path: path_str,
            size: 0,
            is_dir: true,
            extension: String::new(),
            category: "EmptyDir".to_string(),
        });
    }

    files.sort_by(|a, b| b.size.cmp(&a.size));

    Ok(ScanResult { files, total_size })
}



