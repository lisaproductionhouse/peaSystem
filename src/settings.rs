//! What is remembered between runs, as JSON in `%APPDATA%\peaSystem`.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use crate::{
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
        }
    }
}

pub fn path() -> Option<PathBuf> {
    let data = std::env::var_os("APPDATA")?;
    Some(PathBuf::from(data).join("peaSystem").join("settings.json"))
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
        };
        save(&path, &changed).unwrap();
        save(&path, &changed).unwrap();
        assert!(load(&path) == changed);

        fs::write(&path, br#"{ "dark": true }"#).unwrap();
        assert!(load(&path).dark);
        assert_eq!(load(&path).seconds, 30 * 60);

        fs::write(&path, b"not json").unwrap();
        assert!(load(&path) == Settings::default());
        fs::remove_dir_all(folder).unwrap();
    }
}
