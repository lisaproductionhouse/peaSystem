//! The logo on the app's notifications.

use std::{fs, path::PathBuf};

const LOGO: &[u8] = include_bytes!("../../assets/logo.png");

/// GPUI registers the app's name for notifications but no picture, so add one.
pub fn register_toast_icon(app_id: &str) {
    let Some(data) = std::env::var_os("LOCALAPPDATA") else {
        return;
    };
    let folder = PathBuf::from(data).join("peaSystem");
    let logo = folder.join("logo.png");
    if fs::create_dir_all(&folder)
        .and_then(|()| fs::write(&logo, LOGO))
        .is_err()
    {
        return;
    }
    // Notifications work without it, so a failure here is not worth reporting.
    windows_registry::CURRENT_USER
        .create(format!(r"Software\Classes\AppUserModelId\{app_id}"))
        .and_then(|key| key.set_string("IconUri", logo.to_string_lossy()))
        .ok();
}
