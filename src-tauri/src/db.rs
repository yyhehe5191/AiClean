use rusqlite::{params, Connection, Result};
use std::collections::HashMap;
use std::sync::Mutex;
use lazy_static::lazy_static;

lazy_static! {
    static ref DB_CONN: Mutex<Option<Connection>> = Mutex::new(None);
}

pub fn init_db(app_data_dir: std::path::PathBuf) -> Result<(), String> {
    std::fs::create_dir_all(&app_data_dir).map_err(|e| e.to_string())?;
    let db_path = app_data_dir.join("ai_cache.db");
    
    let conn = Connection::open(db_path).map_err(|e| e.to_string())?;
    
    conn.execute(
        "CREATE TABLE IF NOT EXISTS ai_cache (
            path TEXT PRIMARY KEY,
            result TEXT NOT NULL
        )",
        [],
    ).map_err(|e| e.to_string())?;

    let mut db_lock = DB_CONN.lock().unwrap();
    *db_lock = Some(conn);
    
    Ok(())
}

pub fn save_batch(results: HashMap<String, String>) -> Result<(), String> {
    let mut db_lock = DB_CONN.lock().unwrap();
    if let Some(conn) = db_lock.as_mut() {
        let tx = conn.transaction().map_err(|e| e.to_string())?;
        {
            let mut stmt = tx.prepare("INSERT OR REPLACE INTO ai_cache (path, result) VALUES (?1, ?2)").map_err(|e| e.to_string())?;
            for (path, result) in results {
                stmt.execute(params![path, result]).map_err(|e| e.to_string())?;
            }
        }
        tx.commit().map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn get_batch(paths: Vec<String>) -> Result<HashMap<String, String>, String> {
    let db_lock = DB_CONN.lock().unwrap();
    let mut map = HashMap::new();
    
    if let Some(conn) = db_lock.as_ref() {
        if paths.is_empty() {
            return Ok(map);
        }
        
        // SQLite has a limit on the number of variables in a single query (default 999).
        // Chunk the paths array to prevent crashes during deep directory analysis.
        for chunk in paths.chunks(900) {
            let placeholders = vec!["?"; chunk.len()].join(",");
            let query = format!("SELECT path, result FROM ai_cache WHERE path IN ({})", placeholders);
            
            let mut stmt = conn.prepare(&query).map_err(|e| e.to_string())?;
            
            let params_vec: Vec<&dyn rusqlite::ToSql> = chunk.iter().map(|p| p as &dyn rusqlite::ToSql).collect();
            
            let rows = stmt.query_map(rusqlite::params_from_iter(params_vec), |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            }).map_err(|e| e.to_string())?;

            for row in rows {
                if let Ok((path, result)) = row {
                    map.insert(path, result);
                }
            }
        }
    }
    
    Ok(map)
}

pub fn delete_cache(path: &str) -> Result<(), String> {
    let mut db_lock = DB_CONN.lock().unwrap();
    if let Some(conn) = db_lock.as_mut() {
        conn.execute(
            "DELETE FROM ai_cache WHERE path = ?1",
            params![path],
        ).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn delete_cache_prefix(prefix: &str) -> Result<(), String> {
    let mut db_lock = DB_CONN.lock().unwrap();
    if let Some(conn) = db_lock.as_mut() {
        let prefix_win = format!(r"{}\%", prefix);
        let prefix_unix = format!("{}/%", prefix);
        conn.execute(
            "DELETE FROM ai_cache WHERE path = ?1 OR path LIKE ?2 OR path LIKE ?3",
            params![prefix, prefix_win, prefix_unix],
        ).map_err(|e| e.to_string())?;
    }
    Ok(())
}
