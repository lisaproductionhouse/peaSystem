//! Starting with Windows, through the user's `Run` key.

use windows_registry::CURRENT_USER;

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// Where Task Manager notes the startup entries it has switched off.
const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
const NAME: &str = "peaSystem";

/// This executable, told to go straight to the tray.
fn command() -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    Some(format!(r#""{}" --hidden"#, exe.display()))
}

/// Whether this copy of the app will start with Windows.
pub fn autostart_enabled() -> bool {
    let registered = CURRENT_USER
        .open(RUN)
        .and_then(|key| key.get_string(NAME))
        .ok();
    // An odd first byte means it was switched off in Task Manager.
    let switched_off = CURRENT_USER
        .open(APPROVED)
        .and_then(|key| key.get_value(NAME))
        .is_ok_and(|value| value.first().is_some_and(|flags| flags & 1 == 1));
    let ours = registered
        .zip(command())
        .is_some_and(|(registered, ours)| registered.eq_ignore_ascii_case(&ours));
    ours && !switched_off
}

/// Failures are not returned: ask `autostart_enabled` what took effect.
pub fn set_autostart(enabled: bool) {
    let Ok(run) = CURRENT_USER.create(RUN) else {
        return;
    };
    if !enabled {
        run.remove_value(NAME).ok();
        return;
    }
    if let Some(command) = command()
        && run.set_string(NAME, command).is_ok()
        && let Ok(approved) = CURRENT_USER.create(APPROVED)
    {
        // A "disabled" left over from Task Manager would still apply.
        approved.remove_value(NAME).ok();
    }
}
