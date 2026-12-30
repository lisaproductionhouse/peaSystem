//! Speaker mute.

use windows::{
    Win32::{
        Media::Audio::{
            Endpoints::IAudioEndpointVolume, IMMDeviceEnumerator, MMDeviceEnumerator, eConsole,
            eRender,
        },
        System::Com::{
            CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
        },
    },
    core::Result,
};

/// Mutes the default speakers. Unlike the mute key, this can never unmute them.
pub fn mute() -> Result<()> {
    // Declared first, so it is dropped after the COM objects below.
    let _com = Com::init();
    unsafe {
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let speakers = devices.GetDefaultAudioEndpoint(eRender, eConsole)?;
        let volume: IAudioEndpointVolume = speakers.Activate(CLSCTX_ALL, None)?;
        volume.SetMute(true, std::ptr::null())
    }
}

/// COM is set up per thread. `owned` is false when this thread already had it in
/// another mode: calls still work, and there is nothing to undo.
struct Com {
    owned: bool,
}

impl Com {
    fn init() -> Self {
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
