//! Speaker mute.

use windows::{
    Win32::{
        Media::Audio::{
            Endpoints::IAudioEndpointVolume, IMMDeviceEnumerator, MMDeviceEnumerator, eConsole,
            eRender,
        },
        System::Com::{CLSCTX_ALL, CoCreateInstance},
    },
    core::Result,
};

use super::com::Com;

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
