use std::borrow::Cow;

use anyhow::Result;
use gpui::{AssetSource, SharedString};

pub struct Assets;

/// Icons are compiled into the binary, so the .exe needs no side files.
macro_rules! icons {
    ($($name:literal),*) => {
        const ICONS: &[(&str, &[u8])] = &[$((
            concat!("icons/", $name, ".svg"),
            include_bytes!(concat!("../assets/icons/", $name, ".svg")),
        )),*];
    };
}
icons!("menu", "power", "alarm", "bolt", "grid", "moon", "sun", "restart", "lock", "laptop", "logout", "display-off", "mute", "pulse", "close", "battery-low", "battery-full", "minimize", "maximize", "broom", "check", "star", "star-filled", "settings", "invert", "chevron-up", "chevron-down");

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        // The header logo: the same picture as the program's icon.
        if path == "logo.png" {
            let logo = include_bytes!("../assets/logo-header.png");
            return Ok(Some(Cow::Borrowed(logo.as_slice())));
        }
        let found = ICONS.iter().find(|(p, _)| *p == path);
        Ok(found.map(|(_, bytes)| Cow::Borrowed(*bytes)))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let matches = ICONS.iter().filter(|(p, _)| p.starts_with(path));
        Ok(matches.map(|(p, _)| SharedString::from(*p)).collect())
    }
}
