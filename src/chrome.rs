//! Chrome's folders on disk: which of them are only cache, and how big they are.
//!
//! Only what is listed here is counted, and ever to be cleared. Cookies,
//! passwords, history, bookmarks, site storage and extensions are not in it.

use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};

use serde_json::Value;

/// In each profile. Chrome rebuilds these as it needs them.
pub const PROFILE_CACHE: &[&str] = &[
    "Cache",
    "Code Cache",
    "GPUCache",
    "Media Cache",
    "GrShaderCache",
    "ShaderCache",
    "DawnCache",
    "DawnGraphiteCache",
    "DawnWebGPUCache",
];
/// In each profile, only when asked for: the offline data of web apps.
pub const WEB_APP_CACHE: &[&str] = &["Service Worker/CacheStorage"];
/// Shared by all profiles.
pub const SHARED_CACHE: &[&str] = &[
    "ShaderCache",
    "GrShaderCache",
    "GraphiteDawnCache",
    "BrowserMetrics",
    "component_crx_cache",
    "extensions_crx_cache",
    "Crashpad/reports",
];
/// On-device AI models, only when asked for: Chrome may download them again.
pub const AI_MODELS: &[&str] = &["OptGuideOnDeviceModel", "optimization_guide_model_store"];

pub fn user_data_dir() -> Option<PathBuf> {
    let local = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
    Some(local.join("Google").join("Chrome").join("User Data"))
}

#[derive(Clone)]
pub struct Profile {
    pub folder: String,
    pub name: String,
    /// The signed-in account, or empty.
    pub account: String,
    pub path: PathBuf,
}

/// The folders holding a `Preferences` file, named as Chrome shows them.
pub fn profiles(user_data: &Path) -> Vec<Profile> {
    let names = profile_names(user_data);
    let Ok(entries) = fs::read_dir(user_data) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|entry| entry.path().join("Preferences").is_file())
        .map(|entry| {
            let folder = entry.file_name().to_string_lossy().into_owned();
            let (name, account) = names
                .get(&folder)
                .cloned()
                .unwrap_or_else(|| (folder.clone(), String::new()));
            Profile {
                folder,
                name,
                account,
                path: entry.path(),
            }
        })
        .collect()
}

/// Folder name to profile name and account, from `Local State`.
fn profile_names(user_data: &Path) -> HashMap<String, (String, String)> {
    let state: Value = fs::read(user_data.join("Local State"))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default();
    let text = |value: &Value| value.as_str().unwrap_or_default().to_string();
    state["profile"]["info_cache"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(folder, info)| {
            let shown = (text(&info["name"]), text(&info["user_name"]));
            (folder.clone(), shown)
        })
        .filter(|(_, (name, _))| !name.is_empty())
        .collect()
}

#[derive(Clone, Copy, Default)]
pub struct ProfileSize {
    /// Everything in the profile, to sort and pick profiles by.
    pub total: u64,
    pub cache: u64,
    pub web_apps: u64,
}

pub fn measure_profile(profile: &Path) -> ProfileSize {
    ProfileSize {
        total: folder_size(profile),
        cache: dirs_size(profile, PROFILE_CACHE),
        web_apps: dirs_size(profile, WEB_APP_CACHE),
    }
}

/// Bytes in the listed folders of `root`.
pub fn dirs_size(root: &Path, dirs: &[&str]) -> u64 {
    dirs.iter()
        .filter_map(|dir| real_dir(root, dir))
        .map(|dir| folder_size(&dir))
        .sum()
}

/// `root` joined with `relative`, if every step below `root` is a real folder.
pub fn real_dir(root: &Path, relative: &str) -> Option<PathBuf> {
    let mut path = root.to_path_buf();
    for step in relative.split('/') {
        path.push(step);
        let metadata = fs::symlink_metadata(&path).ok()?;
        if is_link(&metadata) || !metadata.is_dir() {
            return None;
        }
    }
    Some(path)
}

/// Bytes under `folder`. Links inside are not followed, and what cannot be
/// read is left out.
fn folder_size(folder: &Path) -> u64 {
    let mut total = 0;
    let mut pending = vec![folder.to_path_buf()];
    while let Some(folder) = pending.pop() {
        let Ok(entries) = fs::read_dir(folder) else {
            continue;
        };
        for entry in entries.flatten() {
            // This looks at a link itself, not at its target.
            let Ok(metadata) = entry.metadata() else {
                continue;
            };
            if is_link(&metadata) {
                continue;
            }
            if metadata.is_dir() {
                pending.push(entry.path());
            } else {
                total += metadata.len();
            }
        }
    }
    total
}

/// Junctions, symlinks and other reparse points: what is behind them may be
/// anywhere on the PC.
fn is_link(metadata: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const REPARSE_POINT: u32 = 0x400;
        metadata.file_attributes() & REPARSE_POINT != 0
    }
    #[cfg(not(windows))]
    {
        metadata.file_type().is_symlink()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(root: &Path, file: &str, bytes: usize) {
        let path = root.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, vec![0; bytes]).unwrap();
    }

    #[test]
    fn only_listed_cache_folders_are_counted_and_links_are_not_followed() {
        let root = std::env::temp_dir().join(format!("peaSystem-chrome-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let data = root.join("User Data");
        write(&data, "Default/Preferences", 2);
        write(&data, "Default/Cookies", 100);
        write(&data, "Default/Cache/Cache_Data/a", 10);
        write(&data, "Default/Service Worker/CacheStorage/b", 5);
        write(&data, "ShaderCache/c", 7);
        write(&data, "OptGuideOnDeviceModel/model", 3);
        write(&data, "Not a profile/file", 1);
        write(&root, "outside/precious", 1000);
        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            symlink(root.join("outside"), data.join("Default/Cache/link")).unwrap();
            symlink(root.join("outside"), data.join("Default/GPUCache")).unwrap();
        }
        fs::write(
            data.join("Local State"),
            br#"{"profile":{"info_cache":{"Default":{"name":"Work","user_name":"a@b.c"}}}}"#,
        )
        .unwrap();

        let found = profiles(&data);
        assert_eq!(found.len(), 1);
        assert_eq!((&*found[0].name, &*found[0].account), ("Work", "a@b.c"));
        let size = measure_profile(&found[0].path);
        assert_eq!((size.total, size.cache, size.web_apps), (117, 10, 5));
        assert_eq!(dirs_size(&data, SHARED_CACHE), 7);
        assert_eq!(dirs_size(&data, AI_MODELS), 3);
        fs::remove_dir_all(root).unwrap();
    }
}
