use crate::devices::Profile;
use windows::{
    Win32::System::Registry::*,
    core::{HSTRING, PCWSTR, Result, w},
};

const PREFS: PCWSTR = w!("Software\\HyperX Tray");
const RUN: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const NAME: PCWSTR = w!("HyperX Tray");
const SYNC: PCWSTR = w!("SyncMute");
const THRESHOLD: PCWSTR = w!("NotifyAt");

pub fn light_taskbar() -> bool {
    read(
        w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
        w!("SystemUsesLightTheme"),
        0,
    ) != 0
}

fn read(path: PCWSTR, key: PCWSTR, default: u32) -> u32 {
    let mut value = default;
    let mut size = size_of_val(&value) as u32;
    unsafe {
        if RegGetValueW(
            HKEY_CURRENT_USER,
            path,
            key,
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut value).cast()),
            Some(&mut size),
        )
        .is_err()
        {
            return default;
        }
    }
    value
}

pub fn sync_enabled() -> bool {
    read(PREFS, SYNC, 1) != 0
}

pub fn toggle_sync() -> Result<()> {
    write(SYNC, u32::from(!sync_enabled()))
}

pub fn threshold() -> u8 {
    match read(PREFS, THRESHOLD, 20) {
        0 => 0,
        n if crate::state::ALERT_LEVELS.contains(&(n as usize)) => n as u8,
        _ => 20,
    }
}

pub fn set_threshold(value: u8) -> Result<()> {
    write(THRESHOLD, u32::from(value))
}

pub fn rate(profile: &Profile) -> Option<u32> {
    let key = HSTRING::from(profile.rate_key);
    match read(PREFS, PCWSTR(key.as_ptr()), 0) {
        seconds if crate::state::VALID_SECONDS_PER_PERCENT.contains(&seconds) => Some(seconds),
        _ => profile
            .rated_hours
            .map(|hours| u32::from(hours) * 3600 / 100),
    }
}

pub fn save_rate(profile: &Profile, seconds: u32) -> Result<()> {
    let key = HSTRING::from(profile.rate_key);
    write(PCWSTR(key.as_ptr()), seconds)
}

fn write(key: PCWSTR, value: u32) -> Result<()> {
    unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            PREFS,
            key,
            REG_DWORD.0,
            Some((&raw const value).cast()),
            size_of_val(&value) as u32,
        )
        .ok()
    }
}

pub fn startup() -> bool {
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            RUN,
            NAME,
            RRF_RT_REG_SZ,
            None,
            None,
            None,
        )
        .is_ok()
    }
}

pub fn toggle_startup() -> Result<()> {
    unsafe {
        if startup() {
            return RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, NAME).ok();
        }
        use std::os::windows::ffi::OsStrExt;
        let path = std::env::current_exe()?;
        let command: Vec<u16> = [34]
            .into_iter()
            .chain(path.as_os_str().encode_wide())
            .chain([34, 0])
            .collect();
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            RUN,
            NAME,
            REG_SZ.0,
            Some(command.as_ptr().cast()),
            (command.len() * 2) as u32,
        )
        .ok()
    }
}
