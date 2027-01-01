//! COM, which is set up per thread.

use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};

/// Keeps COM usable on this thread. Drop it after the objects made with it.
pub struct Com {
    /// False when the thread already had COM in another mode: calls still
    /// work, and there is nothing to undo.
    owned: bool,
}

impl Com {
    pub fn init() -> Self {
        let result = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        Self {
            owned: result.is_ok(),
        }
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        if self.owned {
            unsafe { CoUninitialize() };
        }
    }
}
