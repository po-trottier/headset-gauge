use windows::{
    Win32::System::Registry::*,
    core::{HSTRING, PCWSTR, Result, w},
};

const PREFS: PCWSTR = w!("Software\\Headset Gauge");
const LEGACY: PCWSTR = w!("Software\\HyperX Tray");
const RUN: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const NAME: PCWSTR = w!("Headset Gauge");
const LEGACY_NAME: PCWSTR = w!("HyperX Tray");
const SYNC: PCWSTR = w!("SyncMute");
const THRESHOLD: PCWSTR = w!("NotifyAt");

pub fn light_taskbar() -> bool {
    read(
        w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
        w!("SystemUsesLightTheme"),
    )
    .is_some_and(|v| v != 0)
}

fn read(path: PCWSTR, key: PCWSTR) -> Option<u32> {
    let mut value = 0u32;
    let mut size = size_of_val(&value) as u32;
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            path,
            key,
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut value).cast()),
            Some(&mut size),
        )
        .ok()
        .ok()
        .map(|_| value)
    }
}

fn pref(key: PCWSTR, default: u32) -> u32 {
    read(PREFS, key)
        .or_else(|| read(LEGACY, key))
        .unwrap_or(default)
}

pub fn sync_enabled() -> bool {
    pref(SYNC, 1) != 0
}

pub fn toggle_sync() -> Result<()> {
    write(SYNC, u32::from(!sync_enabled()))
}

pub fn threshold() -> u8 {
    match pref(THRESHOLD, 20) {
        0 => 0,
        n if crate::core::ALERT_LEVELS.contains(&(n as usize)) => n as u8,
        _ => 20,
    }
}

pub fn set_threshold(value: u8) -> Result<()> {
    write(THRESHOLD, u32::from(value))
}

pub fn rate(id: &str, legacy: Option<&str>) -> Option<u32> {
    let name = HSTRING::from(id);
    read(PREFS, PCWSTR(name.as_ptr()))
        .or_else(|| read(LEGACY, PCWSTR(HSTRING::from(legacy?).as_ptr())))
}

pub fn save_rate(id: &str, seconds: u32) -> Result<()> {
    let key = HSTRING::from(id);
    write(PCWSTR(key.as_ptr()), seconds)
}

pub fn separate_icons() -> bool {
    pref(w!("SeparateIcons"), 0) != 0
}
pub fn toggle_icons() -> Result<()> {
    write(w!("SeparateIcons"), u32::from(!separate_icons()))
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
    registered(NAME) || registered(LEGACY_NAME)
}

fn registered(name: PCWSTR) -> bool {
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            RUN,
            name,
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
            for name in [NAME, LEGACY_NAME] {
                if registered(name) {
                    RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, name).ok()?;
                }
            }
            return Ok(());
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
