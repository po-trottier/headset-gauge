use super::{TRAY, icons, prefs};
use crate::state::Status;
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

fn data(window: HWND) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: window,
        uID: 1,
        ..Default::default()
    }
}

fn text(dest: &mut [u16], value: &str) {
    for (slot, c) in dest.iter_mut().zip(value.encode_utf16()) {
        *slot = c
    }
    *dest.last_mut().unwrap() = 0;
}

pub fn remove(window: HWND) {
    unsafe {
        let _ = Shell_NotifyIconW(NIM_DELETE, &data(window));
    }
}

pub fn render(window: HWND, state: Status, summary: &str) -> Result<()> {
    let mut icon = data(window);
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
    let mut info = data(window);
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

pub fn menu(window: HWND, summary: &str, can_sync: bool) -> Result<usize> {
    unsafe {
        let menu = CreatePopupMenu()?;
        let result = (|| {
            for line in summary.lines() {
                AppendMenuW(menu, MF_GRAYED, 0, &HSTRING::from(line))?;
            }
            AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null())?;
            AppendMenuW(menu, MF_STRING, REFRESH, w!("Refresh"))?;
            let settings = submenu(menu, w!("Settings"))?;
            for (id, label, on) in [
                (STARTUP, w!("Start with Windows"), prefs::startup()),
                (SYNC, w!("Sync microphone mute"), prefs::sync_enabled()),
            ] {
                if id == SYNC && !can_sync {
                    continue;
                }
                AppendMenuW(settings, if on { MF_CHECKED } else { MF_STRING }, id, label)?;
            }
            let alerts = submenu(settings, w!("Notify at or below"))?;
            let threshold = prefs::threshold() as usize;
            for value in [0].into_iter().chain(crate::state::ALERT_LEVELS) {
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
