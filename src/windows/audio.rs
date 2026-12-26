use windows::{
    Win32::{
        Devices::FunctionDiscovery::PKEY_Device_FriendlyName,
        Media::Audio::{Endpoints::*, *},
        System::Com::*,
    },
    core::{BSTR, GUID, Result, implement},
};

const CONTEXT: GUID = GUID::from_u128(0x752aa874_e0c7_477a_81ed_51d5b4d13b22);

#[implement(IAudioEndpointVolumeCallback)]
struct Callback {
    window: isize,
}

impl IAudioEndpointVolumeCallback_Impl for Callback_Impl {
    fn OnNotify(&self, info: *mut AUDIO_VOLUME_NOTIFICATION_DATA) -> Result<()> {
        if let Some(data) = unsafe { info.as_ref() }
            && data.guidEventContext != CONTEXT
        {
            super::wake(self.window, super::AUDIO);
        }
        Ok(())
    }
}

pub struct Inputs {
    volumes: Vec<IAudioEndpointVolume>,
    callback: IAudioEndpointVolumeCallback,
}

impl Inputs {
    pub fn connect(window: isize) -> Result<Self> {
        let mut inputs = Self {
            volumes: Vec::new(),
            callback: Callback { window }.into(),
        };
        unsafe {
            let audio: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let devices = audio.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE)?;
            for i in 0..devices.GetCount()? {
                let device = devices.Item(i)?;
                let props = device.OpenPropertyStore(STGM_READ)?;
                let name = String::from_utf16_lossy(&BSTR::try_from(
                    &props.GetValue(&PKEY_Device_FriendlyName)?,
                )?);
                // Never follow the Windows default onto an unrelated microphone.
                if name == "Microphone (HyperX Cloud III S Wireless)"
                    || name == "NGENUITY - Microphone (HyperX Virtual Audio Device)"
                {
                    let volume: IAudioEndpointVolume = device.Activate(CLSCTX_ALL, None)?;
                    volume.RegisterControlChangeNotify(&inputs.callback)?;
                    inputs.volumes.push(volume);
                }
            }
        }
        Ok(inputs)
    }

    pub fn states(&self) -> Result<Vec<bool>> {
        self.volumes
            .iter()
            .map(|v| unsafe { v.GetMute().map(|x| x.as_bool()) })
            .collect()
    }

    pub fn set(&self, mute: bool) -> Result<()> {
        for volume in &self.volumes {
            unsafe {
                if volume.GetMute()?.as_bool() != mute {
                    volume.SetMute(mute, &CONTEXT)?;
                }
            }
        }
        Ok(())
    }
}

impl Drop for Inputs {
    fn drop(&mut self) {
        for volume in &self.volumes {
            unsafe {
                let _ = volume.UnregisterControlChangeNotify(&self.callback);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires the Windows headset input"]
    fn read_live_microphones() {
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).ok().unwrap() };
        let inputs = Inputs::connect(0).unwrap();
        let states = inputs.states().unwrap();
        println!("Windows mute states {states:?}");
        assert!(!states.is_empty());
        drop(inputs);
        unsafe { CoUninitialize() };
    }
}
