//! The only part of the app that changes anything on the PC.

mod audio;
mod power;

use windows::core::Result;

use crate::model::Action;

pub use power::hibernate_available;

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
