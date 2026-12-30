//! Hiding the window to the tray and bringing it back.

use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::Win32::{
    Foundation::HWND,
    UI::WindowsAndMessaging::{
        IsIconic, SW_HIDE, SW_RESTORE, SW_SHOW, SetForegroundWindow, ShowWindow,
    },
};

/// The Win32 window behind a GPUI window.
///
/// Both methods send window messages straight back to GPUI, so never call them
/// from inside an app update.
#[derive(Clone, Copy)]
pub struct NativeWindow(HWND);

impl NativeWindow {
    pub fn of(window: &impl HasWindowHandle) -> Option<Self> {
        match window.window_handle().ok()?.as_raw() {
            RawWindowHandle::Win32(handle) => Some(Self(HWND(handle.hwnd.get() as *mut _))),
            _ => None,
        }
    }

    pub fn hide(self) {
        // The return value only says whether it was visible before.
        unsafe {
            let _ = ShowWindow(self.0, SW_HIDE);
        }
    }

    pub fn reveal(self) {
        unsafe {
            let how = if IsIconic(self.0).as_bool() {
                SW_RESTORE
            } else {
                SW_SHOW
            };
            let _ = ShowWindow(self.0, how);
            let _ = SetForegroundWindow(self.0);
        }
    }
}
