//! Battery state.

use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};

use crate::model::Battery;

/// `None` on a PC without a battery, or when Windows cannot tell.
pub fn read_battery() -> Option<Battery> {
    const NO_BATTERY: u8 = 128;
    const UNKNOWN: u8 = 255;
    let mut status = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut status) }.ok()?;
    let known = status.ACLineStatus != UNKNOWN && status.BatteryLifePercent != UNKNOWN;
    (known && status.BatteryFlag & NO_BATTERY == 0).then_some(Battery {
        percent: status.BatteryLifePercent,
        plugged_in: status.ACLineStatus == 1,
    })
}
