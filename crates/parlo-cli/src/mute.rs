// SPDX-License-Identifier: AGPL-3.0-only
#[cfg(windows)]
mod backend {
    use windows::core::BOOL;
    use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
    use windows::Win32::Media::Audio::{
        eConsole, eRender, IMMDeviceEnumerator, MMDeviceEnumerator,
    };
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED,
    };

    fn volume() -> Result<IAudioEndpointVolume, String> {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let enumerator: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                    .map_err(|error| format!("the speakers could not be listed: {error}"))?;
            let device = enumerator
                .GetDefaultAudioEndpoint(eRender, eConsole)
                .map_err(|error| format!("no speaker answers: {error}"))?;
            device
                .Activate(CLSCTX_ALL, None)
                .map_err(|error| format!("the speaker volume could not be read: {error}"))
        }
    }

    pub struct Muted {
        was_muted: bool,
        volume: IAudioEndpointVolume,
    }

    pub fn mute() -> Result<Muted, String> {
        let volume = volume()?;
        let muted: BOOL = unsafe { volume.GetMute() }
            .map_err(|error| format!("the mute state could not be read: {error}"))?;
        let was_muted = muted.as_bool();
        if !was_muted {
            unsafe { volume.SetMute(true, std::ptr::null()) }
                .map_err(|error| format!("the sound could not be muted: {error}"))?;
        }
        Ok(Muted { was_muted, volume })
    }

    impl Drop for Muted {
        fn drop(&mut self) {
            if !self.was_muted {
                let _ = unsafe { self.volume.SetMute(false, std::ptr::null()) };
            }
        }
    }
}

#[cfg(not(windows))]
mod backend {
    pub struct Muted;

    pub fn mute() -> Result<Muted, String> {
        Err("this platform has no way to silence the speakers yet".to_string())
    }
}

pub use backend::mute;
