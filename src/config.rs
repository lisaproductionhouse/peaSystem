//! Cấu hình JSON trong %APPDATA%\peaSystem, mỗi phần một file.
use std::{fs, path::PathBuf};

use serde::de::DeserializeOwned;

fn path(name: &str) -> Option<PathBuf> {
    let base = PathBuf::from(std::env::var_os("APPDATA")?);
    Some(base.join("peaSystem").join(format!("{name}.json")))
}

/// Thiếu file hoặc file hỏng thì dùng mặc định.
pub fn load<T: DeserializeOwned + Default>(name: &str) -> T {
    path(name)
        .and_then(|file| fs::read(file).ok())
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

pub fn save(name: &str, json: &str) {
    let Some(file) = path(name) else { return };
    if let Some(dir) = file.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let _ = fs::write(file, json);
}
