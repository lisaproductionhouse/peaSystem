//! What is remembered between runs, as JSON next to the program, so that its
//! folder can be carried around.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use crate::{
    cleaner::Order,
    i18n::Lang,
    model::{Action, Trigger},
};

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub dark: bool,
    pub lang: Lang,
    pub action: Action,
    /// Length of the countdown.
    pub seconds: u32,
    pub reminder: bool,
    pub tasks: Vec<Trigger>,
    /// Folders of the pinned Chrome profiles.
    pub pinned: Vec<String>,
    /// How the cleaner's list is sorted.
    pub order: Order,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            dark: false,
            lang: Lang::En,
            action: Action::Sleep,
            seconds: 30 * 60,
            reminder: true,
            tasks: vec![Trigger::BatteryCritical, Trigger::BatteryFull],
            pinned: Vec::new(),
            order: Order::default(),
        }
    }
}

/// The folder of the program, which holds everything the app keeps.
pub fn app_folder() -> Option<PathBuf> {
    Some(std::env::current_exe().ok()?.parent()?.to_path_buf())
}

pub fn path() -> Option<PathBuf> {
    Some(app_folder()?.join("peaSystem.json"))
}

/// Where earlier versions kept the settings.
pub fn old_path() -> Option<PathBuf> {
    let data = std::env::var_os("APPDATA")?;
    Some(PathBuf::from(data).join("peaSystem").join("settings.json"))
}

/// Brings the settings of an earlier version to `path`. A file already there
/// wins.
pub fn migrate(old: &Path, path: &Path, remove_old: bool) {
    if path.exists() || fs::copy(old, path).is_err() || !remove_old {
        return;
    }
    let _ = fs::remove_file(old);
    // Only goes if nothing else is in it.
    if let Some(folder) = old.parent() {
        let _ = fs::remove_dir(folder);
    }
}

/// The defaults when there is no file yet or it cannot be read.
pub fn load(path: &Path) -> Settings {
    fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

/// Writes beside the file first, so a PC going down mid-write keeps the old one.
pub fn save(path: &Path, settings: &Settings) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let partial = path.with_extension("tmp");
    fs::write(&partial, serde_json::to_vec_pretty(settings)?)?;
    fs::rename(partial, path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cleaner::SortBy;

    #[test]
    fn settings_survive_a_round_trip_and_bad_files_mean_defaults() {
        let folder = std::env::temp_dir().join(format!("peaSystem-test-{}", std::process::id()));
        let path = folder.join("settings.json");
        assert!(load(&path) == Settings::default());

        let changed = Settings {
            dark: true,
            lang: Lang::Vi,
            action: Action::Shutdown,
            seconds: 90,
            reminder: false,
            tasks: vec![Trigger::BatteryFull],
            pinned: vec!["Profile 3".into()],
            order: Order {
                by: SortBy::Name,
                ascending: true,
            },
        };
        save(&path, &changed).unwrap();
        save(&path, &changed).unwrap();
        assert!(load(&path) == changed);

        fs::write(&path, br#"{ "dark": true }"#).unwrap();
        assert!(load(&path).dark);
        assert_eq!(load(&path).seconds, 30 * 60);

        fs::write(&path, b"not json").unwrap();
        assert!(load(&path) == Settings::default());

        // The settings of an earlier version move over once.
        let old = folder.join("old").join("settings.json");
        let new = folder.join("new.json");
        save(&old, &changed).unwrap();
        migrate(&old, &new, false);
        assert!(load(&new) == changed && old.exists());
        fs::remove_file(&new).unwrap();
        migrate(&old, &new, true);
        assert!(load(&new) == changed && !folder.join("old").exists());
        save(&old, &Settings::default()).unwrap();
        migrate(&old, &new, true);
        assert!(load(&new) == changed && old.exists());
        fs::remove_dir_all(folder).unwrap();
    }
}
