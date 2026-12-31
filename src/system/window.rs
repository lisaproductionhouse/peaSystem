//! Hiding the window to the tray and bringing it back.

use std::{cell::Cell, rc::Rc};

use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::Win32::{
    Foundation::HWND,
    UI::WindowsAndMessaging::{IsIconic, SW_HIDE, SW_RESTORE, SW_SHOW, ShowWindow},
};

/// The Win32 window behind a GPUI window.
///
/// Both methods send window messages straight back to GPUI, so never call them
/// from inside an app update.
#[derive(Clone)]
pub struct NativeWindow {
    hwnd: HWND,
    /// False while a window created hidden still waits for GPUI to place it.
    placed: Rc<Cell<bool>>,
}

impl NativeWindow {
    pub fn of(window: &impl HasWindowHandle, placed: bool) -> Option<Self> {
        match window.window_handle().ok()?.as_raw() {
            RawWindowHandle::Win32(handle) => Some(Self {
                hwnd: HWND(handle.hwnd.get() as *mut _),
                placed: Rc::new(Cell::new(placed)),
            }),
            _ => None,
        }
    }

    pub fn hide(&self) {
        // The return value only says whether it was visible before.
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
    }

    /// Undoes `hide`, or restores a minimised window. One never shown yet is
    /// left to `Window::activate_window`, which also gives it its position.
    pub fn show(&self) {
        if !self.placed.replace(true) {
            return;
        }
        unsafe {
            let how = if IsIconic(self.hwnd).as_bool() {
                SW_RESTORE
            } else {
                SW_SHOW
            };
            let _ = ShowWindow(self.hwnd, how);
        }
    }
}
