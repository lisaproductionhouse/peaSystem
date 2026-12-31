//! One running copy of the app at a time.

use windows::{
    Win32::{
        Foundation::{ERROR_ALREADY_EXISTS, GetLastError, HANDLE, WAIT_OBJECT_0},
        System::Threading::{CreateEventW, SetEvent, WaitForSingleObject},
        UI::WindowsAndMessaging::{ASFW_ANY, AllowSetForegroundWindow},
    },
    core::{HSTRING, Owned},
};

/// Held by the running copy for as long as it lives.
pub struct Instance {
    /// A second copy sets this to ask the first one to come forward.
    summon: Option<Owned<HANDLE>>,
}

impl Instance {
    /// `None` when a copy is already running. With `summon`, that one is asked
    /// to show itself.
    pub fn claim(name: &str, summon: bool) -> Option<Self> {
        let name = HSTRING::from(format!(r"Local\{name}"));
        // Auto-reset, so each request is seen once.
        let Ok(event) = (unsafe { CreateEventW(None, false, false, &name) }) else {
            // Cannot tell: two copies are better than none.
            return Some(Self { summon: None });
        };
        let exists = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
        let event = unsafe { Owned::new(event) };
        if exists {
            if !summon {
                return None;
            }
            unsafe {
                // The user just launched this process, so it may hand on the
                // right to take the foreground.
                AllowSetForegroundWindow(ASFW_ANY).ok();
                SetEvent(*event).ok();
            }
            return None;
        }
        Some(Self {
            summon: Some(event),
        })
    }

    /// True once after another copy was started.
    pub fn summoned(&self) -> bool {
        self.summon
            .as_ref()
            .is_some_and(|event| unsafe { WaitForSingleObject(**event, 0) } == WAIT_OBJECT_0)
    }
}
