//! Battery state.

use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};

/// False on desktops, where a battery warning could never fire.
pub fn has_battery() -> bool {
    const NO_BATTERY: u8 = 128;
    let mut status = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut status) }.is_ok() && status.BatteryFlag & NO_BATTERY == 0
}
