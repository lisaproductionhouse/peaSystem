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

/// Those of `folders` that are still profiles, with the names Chrome shows,
/// in name order.
pub fn named_profiles(user_data: &Path, folders: &[String]) -> Vec<(String, String)> {
    if folders.is_empty() {
        return Vec::new();
    }
    let names = profile_names(user_data);
    let mut found: Vec<_> = folders
        .iter()
        .filter(|folder| user_data.join(folder).join("Preferences").is_file())
        .map(|folder| {
            let name = names.get(folder).map_or(folder, |(name, _)| name);
            (folder.clone(), name.clone())
        })
        .collect();
    found.sort_by_cached_key(|(_, name)| name_order(name));
    found
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Part {
    Number(u128),
    Text(String),
}

/// Ignores case and counts numbers, so "Fate6" comes before "Fate11".
pub fn name_order(name: &str) -> impl Ord + use<> {
    let mut parts = Vec::new();
    let mut rest = name;
    while let Some(first) = rest.chars().next() {
        let digits = first.is_ascii_digit();
        let end = rest.find(|c: char| c.is_ascii_digit() != digits);
        let (part, tail) = rest.split_at(end.unwrap_or(rest.len()));
        parts.push(if digits {
            Part::Number(part.parse().unwrap_or(u128::MAX))
        } else {
            Part::Text(part.to_lowercase())
        });
        rest = tail;
    }
    parts
}

/// Whether a window with this taskbar identity is a browser window of the
/// profile in `folder`. Chrome gives each profile its own, such as
/// `Chrome.UserData.Profile3`, and leaves out the default profile. A per-user
/// install adds some letters after `Chrome`.
pub fn is_profile_window(app_id: &str, folder: &str) -> bool {
    // Installed web apps put a `_crx_` name there, which fails this.
    let is_browser = |base: &str| {
        base == "Chrome"
            || base.strip_prefix("Chrome.").is_some_and(|user| {
                !user.is_empty() && user.chars().all(|c| c.is_ascii_alphanumeric())
            })
    };
    let own: String = format!(".UserData.{folder}")
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '.')
        .collect();
    let named = app_id.strip_suffix(&own).is_some_and(is_browser);
    named || (folder == "Default" && is_browser(app_id))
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

/// What a clean-up freed, and what would not go.
#[derive(Clone, Copy, Default)]
pub struct Cleared {
    pub freed: u64,
    pub left: u64,
}

/// Empties the listed folders of `root`; the folders themselves stay.
pub fn clear_dirs(root: &Path, dirs: &[&str]) -> Cleared {
    let mut cleared = Cleared::default();
    for folder in dirs.iter().filter_map(|dir| real_dir(root, dir)) {
        let before = folder_size(&folder);
        empty(&folder);
        let after = folder_size(&folder);
        cleared.freed += before.saturating_sub(after);
        cleared.left += after;
    }
    cleared
}

/// Deletes what is in `folder`. Links stay, and so does all they lead to; so
/// do files that are in use.
fn empty(folder: &Path) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        if is_link(&metadata) {
            continue;
        }
        let path = entry.path();
        if metadata.is_dir() {
            empty(&path);
            // Fails, as it should, while anything is left inside.
            let _ = fs::remove_dir(&path);
        } else {
            remove_file(&path, &metadata);
        }
    }
}

/// Like `Remove-Item -Force`: read-only files go too.
fn remove_file(path: &Path, metadata: &fs::Metadata) {
    if fs::remove_file(path).is_ok() {
        return;
    }
    let mut permissions = metadata.permissions();
    if permissions.readonly() {
        // On Windows this only clears the read-only attribute.
        #[allow(clippy::permissions_set_readonly_false)]
        permissions.set_readonly(false);
        if fs::set_permissions(path, permissions).is_ok() {
            let _ = fs::remove_file(path);
        }
    }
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

    #[test]
    fn chrome_windows_are_matched_to_their_profile() {
        let matches = is_profile_window;
        assert!(matches("Chrome.UserData.Profile11", "Profile 11"));
        assert!(!matches("Chrome.UserData.Profile11", "Profile 1"));
        assert!(!matches("Chrome.UserData.Profile11", "Default"));
        assert!(matches("Chrome", "Default"));
        assert!(matches("Chrome.ABC234.UserData.Profile3", "Profile 3"));
        assert!(matches("Chrome.ABC234", "Default"));
        assert!(!matches("Chrome._crx_abc.UserData.Profile3", "Profile 3"));
        assert!(!matches("MSEdge", "Default"));
    }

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
        let pinned = ["Default".to_string(), "Deleted".to_string()];
        let named = named_profiles(&data, &pinned);
        assert_eq!(named, [("Default".to_string(), "Work".to_string())]);
        assert!(name_order("fate6") < name_order("Fate11"));
        assert_eq!((&*found[0].name, &*found[0].account), ("Work", "a@b.c"));
        let size = measure_profile(&found[0].path);
        assert_eq!((size.total, size.cache, size.web_apps), (117, 10, 5));
        assert_eq!(dirs_size(&data, SHARED_CACHE), 7);
        assert_eq!(dirs_size(&data, AI_MODELS), 3);

        let cleared = clear_dirs(&found[0].path, PROFILE_CACHE);
        assert_eq!((cleared.freed, cleared.left), (10, 0));
        assert!(data.join("Default/Cache").is_dir());
        assert!(!data.join("Default/Cache/Cache_Data").exists());
        assert!(data.join("Default/Cookies").is_file());
        assert!(data.join("Default/Service Worker/CacheStorage/b").is_file());
        assert!(root.join("outside/precious").is_file());
        #[cfg(unix)]
        assert!(data.join("Default/Cache/link").exists());
        assert_eq!(dirs_size(&data, SHARED_CACHE), 7);
        fs::remove_dir_all(root).unwrap();
    }
}
