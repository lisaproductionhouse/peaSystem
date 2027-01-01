//! The logo on the app's notifications.

use std::{fs, path::PathBuf};

use crate::settings;

const LOGO: &[u8] = include_bytes!("../../assets/logo.png");

/// GPUI registers the app's name for notifications but no picture, so add one.
/// Windows reads it from a file, which sits with the app.
pub fn register_toast_icon(app_id: &str) {
    remove_old_logo();
    let Some(folder) = settings::app_folder() else {
        return;
    };
    let logo = folder.join("peaSystem.png");
    if fs::write(&logo, LOGO).is_err() {
        return;
    }
    // Notifications work without it, so a failure here is not worth reporting.
    windows_registry::CURRENT_USER
        .create(format!(r"Software\Classes\AppUserModelId\{app_id}"))
        .and_then(|key| key.set_string("IconUri", logo.to_string_lossy()))
        .ok();
}

/// Earlier versions put the picture under `%LOCALAPPDATA%`.
fn remove_old_logo() {
    let Some(data) = std::env::var_os("LOCALAPPDATA") else {
        return;
    };
    let folder = PathBuf::from(data).join("peaSystem");
    let _ = fs::remove_file(folder.join("logo.png"));
    // Only goes if nothing else is in it.
    let _ = fs::remove_dir(folder);
}
