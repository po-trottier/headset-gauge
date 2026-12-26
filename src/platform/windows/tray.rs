use super::{TRAY, icons, prefs};
use crate::core::Status;
use windows::{
    Win32::{
        Foundation::*,
        UI::{Shell::*, WindowsAndMessaging::*},
    },
    core::{HSTRING, PCWSTR, Result, w},
};

pub const REFRESH: usize = 1;
pub const STARTUP: usize = 2;
pub const SYNC: usize = 3;
pub const OFF: usize = 4;
pub const EXIT: usize = 5;
pub const SEPARATE: usize = 6;

#[derive(Default)]
pub struct Menu {
    pub summary: String,
    pub can_sync: bool,
    pub devices: Vec<(u32, String)>,
    pub selected: u32,
}

fn data(window: HWND, id: u32) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: window,
        uID: id,
        ..Default::default()
    }
}

fn text(dest: &mut [u16], value: &str) {
    for (slot, c) in dest.iter_mut().zip(value.encode_utf16()) {
        *slot = c
    }
    *dest.last_mut().unwrap() = 0;
}

pub fn remove(window: HWND, id: u32) {
    unsafe {
        let _ = Shell_NotifyIconW(NIM_DELETE, &data(window, id));
    }
}

pub fn render(window: HWND, id: u32, state: Status, summary: &str) -> Result<()> {
    let mut icon = data(window, id);
    icon.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    icon.uCallbackMessage = TRAY;
    icon.hIcon = icons::create(state)?;
    text(&mut icon.szTip, summary);
    unsafe {
        let ok = Shell_NotifyIconW(NIM_MODIFY, &icon).as_bool()
            || Shell_NotifyIconW(NIM_ADD, &icon).as_bool();
        let _ = DestroyIcon(icon.hIcon);
        if !ok {
            return Err(windows::core::Error::from_thread());
        }
    }
    Ok(())
}

pub fn notify(window: HWND, title: &str, message: &str) {
    let mut info = data(window, 1);
    info.uFlags = NIF_INFO;
    info.dwInfoFlags = NIIF_WARNING | NIIF_RESPECT_QUIET_TIME;
    text(&mut info.szInfoTitle, title);
    text(&mut info.szInfo, message);
    unsafe {
        let _ = Shell_NotifyIconW(NIM_MODIFY, &info);
    }
}

fn submenu(parent: HMENU, label: PCWSTR) -> Result<HMENU> {
    unsafe {
        let child = CreatePopupMenu()?;
        if let Err(error) = AppendMenuW(parent, MF_POPUP, child.0 as usize, label) {
            let _ = DestroyMenu(child);
            return Err(error);
        }
        Ok(child)
    }
}

fn add_settings(settings: HMENU, view: &Menu) -> Result<()> {
    unsafe {
        for (id, label, on) in [
            (STARTUP, w!("Start with Windows"), prefs::startup()),
            (
                SEPARATE,
                w!("One icon per headset"),
                prefs::separate_icons(),
            ),
            (SYNC, w!("Sync microphone mute"), prefs::sync_enabled()),
        ] {
            if id == SYNC && !view.can_sync {
                continue;
            }
            let mut flags = if on { MF_CHECKED } else { MF_STRING };
            if id == SEPARATE && view.devices.len() < 2 {
                flags |= MF_GRAYED;
            }
            AppendMenuW(settings, flags, id, label)?;
        }
        let alerts = submenu(settings, w!("Notify at or below"))?;
        let threshold = prefs::threshold() as usize;
        for value in [0].into_iter().chain(crate::core::ALERT_LEVELS) {
            let label = if value == 0 {
                HSTRING::from("Off")
            } else {
                HSTRING::from(format!("{value}%"))
            };
            let flags = if value == threshold {
                MF_CHECKED
            } else {
                MF_STRING
            };
            AppendMenuW(alerts, flags, if value == 0 { OFF } else { value }, &label)?;
        }
    }
    Ok(())
}

pub fn menu(window: HWND, view: &Menu) -> Result<usize> {
    unsafe {
        let menu = CreatePopupMenu()?;
        let result = (|| {
            for line in view.summary.lines() {
                AppendMenuW(menu, MF_GRAYED, 0, &HSTRING::from(line))?;
            }
            AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null())?;
            if view.devices.len() > 1 {
                let devices = submenu(menu, w!("Headsets"))?;
                for (id, label) in &view.devices {
                    let flags = if *id == view.selected {
                        MF_CHECKED
                    } else {
                        MF_STRING
                    };
                    AppendMenuW(devices, flags, *id as usize, &HSTRING::from(label.as_str()))?;
                }
            }
            AppendMenuW(menu, MF_STRING, REFRESH, w!("Refresh"))?;
            let settings = submenu(menu, w!("Settings"))?;
            add_settings(settings, view)?;
            AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null())?;
            AppendMenuW(menu, MF_STRING, EXIT, w!("Exit"))?;
            let mut cursor = POINT::default();
            GetCursorPos(&mut cursor)?;
            let _ = SetForegroundWindow(window);
            let cmd = TrackPopupMenu(
                menu,
                TPM_RIGHTBUTTON | TPM_RETURNCMD | TPM_NONOTIFY,
                cursor.x,
                cursor.y,
                None,
                window,
                None,
            );
            let _ = PostMessageW(Some(window), WM_NULL, WPARAM(0), LPARAM(0));
            Ok(cmd.0 as usize)
        })();
        let _ = DestroyMenu(menu);
        result
    }
}

#[cfg(test)]
#[test]
fn separate_icons_stays_visible_and_requires_two_receivers() -> Result<()> {
    let mut view = Menu::default();
    for count in 0..=2 {
        let state = unsafe {
            let menu = CreatePopupMenu()?;
            add_settings(menu, &view)?;
            let state = GetMenuState(menu, SEPARATE as u32, MF_BYCOMMAND);
            DestroyMenu(menu)?;
            state
        };
        assert_ne!(state, u32::MAX, "Missing setting for {count} receivers");
        assert_eq!(state & MF_GRAYED.0 != 0, count < 2);
        view.devices.push((count, String::new()));
    }
    Ok(())
}
