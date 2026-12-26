mod audio;
mod icons;
mod lifecycle;
mod prefs;
mod tray;

use crate::{
    devices::Profile,
    headset::Receiver,
    state::{Discharge, Event, LowAlert, Status, sync_target},
};
use lifecycle::log;
use std::{
    cell::RefCell,
    sync::{OnceLock, mpsc::TryRecvError},
    time::Instant,
};
use windows::{
    Win32::{
        Foundation::*,
        System::{Com::*, LibraryLoader::GetModuleHandleW, Threading::CreateMutexW},
        UI::{HiDpi::*, WindowsAndMessaging::*},
    },
    core::{Result, w},
};

const TRAY: u32 = WM_APP + 1;
const USB: u32 = WM_APP + 2;
const AUDIO: u32 = WM_APP + 3;
const REDRAW: u32 = WM_APP + 4;
const RESCAN: usize = 1;
const RETRY: usize = 2;
static TASKBAR: OnceLock<u32> = OnceLock::new();

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

fn wake(window: isize, message: u32) {
    unsafe {
        let _ = PostMessageW(Some(HWND(window as _)), message, WPARAM(0), LPARAM(0));
    }
}

#[derive(Default)]
struct App {
    window: HWND,
    receiver: Option<Receiver>,
    inputs: Option<audio::Inputs>,
    status: Status,
    discharge: Discharge,
    seconds_per_percent: Option<u32>,
    synced: Option<bool>,
    alert: LowAlert,
    retries: u8,
    icon_visible: Option<bool>,
}

impl App {
    fn profile(&self) -> Option<&'static Profile> {
        self.receiver.as_ref().map(|rx| rx.profile)
    }

    fn refresh(&mut self) {
        let window = self.window.0 as isize;
        self.synced = None;
        if self.receiver.is_none() {
            self.receiver = Receiver::open(move || wake(window, USB));
            if let Some(profile) = self.profile() {
                self.seconds_per_percent = prefs::rate(profile);
                self.discharge = Discharge::default();
                self.alert = LowAlert::default();
            }
        }
        let snapshot = self
            .receiver
            .as_ref()
            .and_then(|rx| rx.snapshot(self.status));
        let status = snapshot.unwrap_or_default();
        if self.status.battery != status.battery || self.status.charging != status.charging {
            self.discharge = Discharge::default();
        }
        self.status = status;
        let names = self.profile().map_or(&[][..], |p| p.windows_inputs);
        self.inputs = if names.is_empty() {
            None
        } else {
            audio::Inputs::connect(window, names).ok()
        };
        self.sync();
        let missing = snapshot.is_none()
            || self
                .profile()
                .is_some_and(|p| p.protocol.incomplete(self.status))
            || (self.status.connected
                && !names.is_empty()
                && self
                    .inputs
                    .as_ref()
                    .and_then(|i| i.states().ok())
                    .is_none_or(|v| v.is_empty()));
        if missing && self.retries < 3 {
            self.retries += 1;
            schedule(self.window, RETRY, 2000 * u32::from(self.retries));
        } else {
            unsafe {
                let _ = KillTimer(Some(self.window), RETRY);
            }
        }
    }

    fn sync(&mut self) {
        let previous = self.synced.take();
        if !self.profile().is_some_and(Profile::can_sync) || !prefs::sync_enabled() {
            return;
        }
        let (Some(rx), Some(inputs), Some(hw)) = (&self.receiver, &self.inputs, self.status.muted)
        else {
            return;
        };
        let Ok(states) = inputs.states() else { return };
        if states.is_empty() {
            return;
        }
        let desired = sync_target(hw, &states, previous);
        if hw != desired {
            self.status.muted = rx.set_mute(desired);
            if self.status.muted != Some(desired) {
                // Keep the Windows mics closed if the receiver didn't confirm unmute.
                let _ = inputs.set(true);
                return;
            }
        }
        if inputs.set(desired).is_ok()
            && inputs
                .states()
                .is_ok_and(|v| v.iter().all(|m| *m == desired))
        {
            self.synced = Some(desired);
        }
    }

    fn on_usb(&mut self) {
        while let Some(rx) = &self.receiver {
            match rx.events.try_recv() {
                Ok(Event::Link(true)) => {
                    if self.status.connected && rx.profile.protocol.snapshot.is_none() {
                        continue;
                    }
                    self.status.connected = true;
                    self.discharge = Discharge::default();
                    self.retries = 0;
                    self.refresh();
                }
                Ok(Event::Link(false)) => {
                    self.status = Status::default();
                    self.synced = None;
                }
                Ok(_) if !self.status.connected && rx.profile.protocol.snapshot.is_some() => {
                    self.refresh()
                }
                Ok(Event::Battery(level)) => {
                    if let Some(seconds) = self.discharge.sample(self.status, level, Instant::now())
                    {
                        let rate = self
                            .seconds_per_percent
                            .map_or(seconds, |old| (3 * old + seconds) / 4);
                        self.seconds_per_percent = Some(rate);
                        let _ = prefs::save_rate(rx.profile, rate);
                    }
                    self.status.connected = true;
                    self.status.battery = Some(level);
                }
                Ok(Event::Charging(value)) => {
                    if value {
                        self.discharge = Discharge::default();
                    }
                    self.status.connected = true;
                    self.status.charging = Some(value);
                }
                Ok(Event::Muted(value)) => {
                    self.status.connected = true;
                    if self.status.muted != Some(value) {
                        self.status.muted = rx.confirmed_mute(value);
                        self.sync();
                    }
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    self.receiver = None;
                    self.inputs = None;
                    self.status = Status::default();
                    self.synced = None;
                    schedule(self.window, RESCAN, 800);
                }
            }
        }
    }

    fn mic_text(&self) -> String {
        let device = match self.status.muted {
            Some(true) => "Mic muted",
            Some(false) => "Mic unmuted",
            None => "Mic unavailable",
        };
        if self.profile().is_none_or(|p| p.windows_inputs.is_empty()) {
            return device.into();
        }
        let states = self.inputs.as_ref().and_then(|i| i.states().ok());
        let win = match states.as_deref() {
            None | Some([]) => "unavailable",
            Some(v) if v.iter().all(|&x| x) => "muted",
            Some(v) if v.iter().all(|&x| !x) => "unmuted",
            _ => "mixed",
        };
        format!("{device} · Windows {win}")
    }

    fn name(&self, full: bool) -> String {
        match self.profile() {
            Some(p) if full => format!("{} {}", p.brand, p.model),
            Some(p) => p.model.into(),
            None => "Headset".into(),
        }
    }

    fn summary(&self, full: bool) -> String {
        let mut text = format!(
            "{} · {}",
            self.name(full),
            self.status.battery_text(self.seconds_per_percent)
        );
        if self.status.muted.is_some()
            || self
                .profile()
                .is_some_and(|p| p.protocol.muted.is_some() || !p.windows_inputs.is_empty())
        {
            text.push('\n');
            text.push_str(&self.mic_text());
        }
        text
    }

    fn draw(&mut self) {
        if let Err(error) = tray::render(self.window, self.status, &self.summary(true)) {
            if self.icon_visible != Some(false) {
                log(&format!("Tray icon unavailable ({error}). Retrying"));
                self.icon_visible = Some(false);
            }
            schedule(self.window, REDRAW as usize, 3000);
            return;
        }
        if self.icon_visible != Some(true) {
            log("Tray icon registered");
            self.icon_visible = Some(true);
        }
        if self.alert.update(self.status, prefs::threshold()) {
            tray::notify(
                self.window,
                &format!("{} · Low battery", self.name(true)),
                &format!(
                    "{}% remaining. Connect the charging cable.",
                    self.status.battery.unwrap()
                ),
            );
        }
    }

    fn command(&mut self, id: usize) -> Result<()> {
        match id {
            tray::REFRESH => {
                self.retries = 0;
                self.refresh()
            }
            tray::STARTUP => prefs::toggle_startup()?,
            tray::SYNC => {
                prefs::toggle_sync()?;
                self.refresh()
            }
            tray::OFF => prefs::set_threshold(0)?,
            level if crate::state::ALERT_LEVELS.contains(&level) => {
                prefs::set_threshold(level as u8)?
            }
            tray::EXIT => {
                unsafe { PostQuitMessage(tray::EXIT as i32) };
                return Ok(());
            }
            _ => return Ok(()),
        }
        self.draw();
        Ok(())
    }
}

fn schedule(window: HWND, id: usize, delay: u32) {
    unsafe {
        SetTimer(Some(window), id, delay, None);
    }
}

fn with_app(f: impl FnOnce(&mut App)) {
    APP.with(|cell| {
        if let Ok(mut slot) = cell.try_borrow_mut()
            && let Some(app) = slot.as_mut()
        {
            f(app);
        }
    });
}

unsafe extern "system" fn procedure(window: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        TRAY if matches!(l.0 as u32, WM_RBUTTONUP | WM_LBUTTONUP | WM_CONTEXTMENU) => {
            let mut summary = String::new();
            let mut can_sync = false;
            with_app(|app| {
                summary = app.summary(false);
                can_sync = app.profile().is_some_and(Profile::can_sync);
            });
            if let Ok(cmd) = tray::menu(window, &summary, can_sync) {
                with_app(|app| {
                    if let Err(e) = app.command(cmd) {
                        tray::notify(window, "Unable to save setting", &e.to_string());
                    }
                });
            }
        }
        USB | AUDIO | REDRAW => with_app(|app| {
            if msg == USB {
                app.on_usb()
            }
            if msg == AUDIO {
                app.sync()
            }
            app.draw();
        }),
        WM_DEVICECHANGE if w.0 as u32 == DBT_DEVNODES_CHANGED => schedule(window, RESCAN, 900),
        WM_POWERBROADCAST if w.0 as u32 == PBT_APMRESUMEAUTOMATIC => {
            with_app(|app| app.discharge = Discharge::default());
            schedule(window, RESCAN, 1200);
            return LRESULT(1);
        }
        WM_TIMER => {
            unsafe {
                let _ = KillTimer(Some(window), w.0);
            }
            with_app(|app| {
                if w.0 == RESCAN {
                    app.retries = 0;
                }
                if matches!(w.0, RESCAN | RETRY) {
                    app.refresh();
                }
                app.draw();
            });
        }
        WM_SETTINGCHANGE | WM_THEMECHANGED | WM_DPICHANGED | WM_DISPLAYCHANGE => {
            wake(window.0 as isize, REDRAW)
        }
        _ if TASKBAR.get() == Some(&msg) => wake(window.0 as isize, REDRAW),
        WM_ENDSESSION if w.0 != 0 => {
            log("STOP Windows is ending the session");
            unsafe { PostQuitMessage(WM_ENDSESSION as i32) };
        }
        WM_DESTROY | WM_CLOSE => unsafe { PostQuitMessage(msg as i32) },
        _ => return unsafe { DefWindowProcW(window, msg, w, l) },
    }
    LRESULT(0)
}

fn message_loop() -> Result<()> {
    unsafe {
        let instance = GetModuleHandleW(None)?.into();
        let name = w!("HyperX Tray");
        let class = WNDCLASSW {
            lpfnWndProc: Some(procedure),
            hInstance: instance,
            lpszClassName: name,
            ..Default::default()
        };
        if RegisterClassW(&class) == 0 {
            return Err(windows::core::Error::from_thread());
        }
        let _ = TASKBAR.set(RegisterWindowMessageW(w!("TaskbarCreated")));
        // A hidden top-level window receives Explorer, USB and power broadcasts.
        let window = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            name,
            name,
            WS_OVERLAPPED,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(instance),
            None,
        )?;
        APP.set(Some(App {
            window,
            ..Default::default()
        }));
        with_app(|app| {
            app.refresh();
            app.draw();
        });
        let mut msg = MSG::default();
        let result = loop {
            match GetMessageW(&mut msg, None, 0, 0).0 {
                -1 => break Err(windows::core::Error::from_thread()),
                0 => {
                    match msg.wParam.0 as u32 {
                        WM_ENDSESSION => (),
                        WM_CLOSE => log("STOP Window close requested (WM_CLOSE)"),
                        code if code == tray::EXIT as u32 => log("STOP Exit selected in tray menu"),
                        code => {
                            break Err(windows::core::Error::new(
                                E_UNEXPECTED,
                                format!("Unexpected WM_QUIT (code {code})"),
                            ));
                        }
                    }
                    break Ok(());
                }
                _ => DispatchMessageW(&msg),
            };
        };
        APP.set(None);
        tray::remove(window);
        let _ = DestroyWindow(window);
        result
    }
}

fn start() -> Result<()> {
    unsafe {
        let mutex = CreateMutexW(None, false, w!("Local\\HyperXTray.SingleInstance"))?;
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let _ = CloseHandle(mutex);
            return Ok(());
        }
        lifecycle::started();
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
        let result = message_loop();
        CoUninitialize();
        let _ = CloseHandle(mutex);
        result
    }
}

pub fn run() {
    std::panic::set_hook(Box::new(|panic| log(&format!("Panic {panic}"))));
    let result = if std::env::args_os().nth(1).is_some_and(|a| a == "--tray") {
        start()
    } else {
        lifecycle::supervise().map_err(Into::into)
    };
    if let Err(error) = result {
        log(&format!("STOP Application error ({error})"));
        std::process::exit(1);
    }
}
