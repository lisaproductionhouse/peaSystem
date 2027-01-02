//! Everything that talks to Windows.

mod audio;
mod autostart;
mod battery;
mod chrome;
mod com;
mod instance;
mod power;
mod toast;
mod tray;
mod window;

use windows::core::Result;

use crate::model::Action;

pub use autostart::{autostart_enabled, set_autostart};
pub use battery::read_battery;
pub use chrome::{
    chrome_has_windows, chrome_running, chrome_window_ids, close_chrome_windows, end_chrome,
    open_chrome_profile,
};
pub use instance::Instance;
pub use power::{KeepAwake, hibernate_available};
pub use toast::register_toast_icon;
pub use tray::{Tray, TrayCommand, TrayLabels};
pub use window::NativeWindow;

/// Runs the action right away. Sleep and hibernate only return once the PC has
/// woken up again, so call this off the UI thread.
pub fn perform(action: Action) -> Result<()> {
    match action {
        Action::Shutdown => power::shutdown(),
        Action::Restart => power::restart(),
        Action::Sleep => power::sleep(),
        Action::Lock => power::lock(),
        Action::Hibernate => power::hibernate(),
        Action::SignOut => power::sign_out(),
        Action::DisplayOff => power::display_off(),
        Action::MuteAudio => audio::mute(),
    }
}
