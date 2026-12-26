mod audio;
pub(crate) mod hid;
mod icons;
mod lifecycle;
mod prefs;
#[cfg(test)]
mod tests;
mod tray;

use crate::{
    core::{
        Event, Status,
        battery::Discharge,
        manager::{Headset, device_key, shared_input},
        sync_target,
    },
    transport::{Discovery, Receiver, Update},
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

struct Session {
    id: u32,
    state: Headset,
    key: String,
    rx: Receiver,
    inputs: Option<audio::Inputs>,
    ambiguous: bool,
}

impl Session {
    fn refresh(&mut self) -> bool {
        let snapshot = self.rx.snapshot(self.state.status);
        self.state.replace(snapshot.unwrap_or_default());
        self.sync();
        let p = self.state.profile;
        snapshot.is_none()
            || p.protocol.incomplete(self.state.status)
            || (self.state.status.connected
                && !self.ambiguous
                && !p.windows_inputs.is_empty()
                && self
                    .inputs
                    .as_ref()
                    .and_then(|a| a.states().ok())
                    .is_none_or(|v| v.is_empty()))
    }

    fn sync(&mut self) {
        let previous = self.state.synced.take();
        if !self.state.profile.can_sync() || !prefs::sync_enabled() {
            return;
        }
        let (Some(inputs), Some(hw)) = (&self.inputs, self.state.status.muted) else {
            return;
        };
        let Ok(states) = inputs.states() else { return };
        if states.is_empty() {
            return;
        }
        let desired = sync_target(hw, &states, previous);
        if hw != desired {
            self.state.status.muted = self.rx.set_mute(desired);
            if self.state.status.muted != Some(desired) {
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
            self.state.synced = Some(desired);
        }
    }

    fn on_usb(&mut self) -> bool {
        loop {
            let sample = match self.rx.events.try_recv() {
                Ok(Update::Sample(status)) => status,
                Ok(Update::Change(event)) => {
                    let mut s = self.state.status;
                    match event {
                        Event::Link(false) => {
                            self.state.replace(Status::default());
                            continue;
                        }
                        Event::Link(true) => {
                            if !s.connected {
                                self.state.status.connected = true;
                                self.state.discharge = Discharge::default();
                                self.refresh();
                            }
                            continue;
                        }
                        _ if !s.connected && self.state.profile.protocol.snapshot.is_some() => {
                            self.refresh();
                            continue;
                        }
                        Event::Battery(level) => s.battery = Some(level),
                        Event::Charging(charging) => s.charging = Some(charging),
                        Event::Muted(value) => {
                            self.state.status.connected = true;
                            if s.muted != Some(value) {
                                self.state.status.muted = self.rx.confirmed_mute(value);
                                self.sync();
                            }
                            continue;
                        }
                    }
                    s.connected = true;
                    s
                }
                Err(TryRecvError::Empty) => return true,
                Err(TryRecvError::Disconnected) => return false,
            };
            if let Some(rate) = self.state.sample(sample, Instant::now()) {
                let _ = prefs::save_rate(&self.key, rate);
            }
        }
    }

    fn mic_text(&self) -> String {
        let device = match self.state.status.muted {
            Some(true) => "Mic muted",
            Some(false) => "Mic unmuted",
            None => "Mic unavailable",
        };
        if self.state.profile.windows_inputs.is_empty() {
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
        let p = self.state.profile;
        let mut name = if full {
            format!("{} {}", p.brand, p.model)
        } else {
            p.model.to_string()
        };
        if self.ambiguous {
            name.push_str(&format!(" #{}", self.id - 100));
        }
        name
    }

    fn summary(&self, full: bool) -> String {
        let p = self.state.profile;
        let mut text = format!("{} · {}", self.name(full), self.state.battery_text());
        if self.state.status.muted.is_some()
            || p.protocol.muted.is_some()
            || !p.windows_inputs.is_empty()
        {
            text.push('\n');
            text.push_str(&self.mic_text());
        }
        text
    }
}

#[derive(Default)]
struct App {
    window: HWND,
    sessions: Vec<Session>,
    selection: Option<u32>,
    next: u32,
    icons: Vec<u32>,
    retries: u8,
    icon_visible: Option<bool>,
}

impl App {
    fn refresh(&mut self, manual: bool) {
        let window = self.window.0 as isize;
        let mut missing = false;
        if let Some(scan) = Discovery::scan() {
            self.sessions
                .retain(|s| scan.found.iter().any(|(_, path)| path == &s.rx.path));
            for &(profile, ref path) in &scan.found {
                if self.sessions.iter().any(|s| s.rx.path == *path) {
                    continue;
                }
                let Some(rx) = scan.open(profile, path, move || wake(window, USB)) else {
                    missing = true;
                    continue;
                };
                self.next += 1;
                let key = device_key(profile, path.as_bytes());
                let legacy = profile.legacy_rate.filter(|_| {
                    scan.found
                        .iter()
                        .filter(|(p, _)| p.id == profile.id)
                        .count()
                        == 1
                });
                let state = Headset::new(profile, prefs::rate(&key, legacy));
                self.sessions.push(Session {
                    id: self.next + 100,
                    state,
                    key,
                    rx,
                    inputs: None,
                    ambiguous: false,
                });
            }
            for s in &mut self.sessions {
                let others = scan
                    .found
                    .iter()
                    .filter(|(_, path)| path != &s.rx.path)
                    .map(|(p, _)| *p);
                let p = s.state.profile;
                s.ambiguous = others.clone().any(|other| other.id == p.id);
                // The worker already takes its first sample. USB broadcasts must not poll it.
                if p.protocol.poll_seconds.is_some() && !manual {
                    continue;
                }
                let conflict = shared_input(p, others);
                s.inputs = if p.windows_inputs.is_empty() || conflict {
                    None
                } else {
                    audio::Inputs::connect(window, p.windows_inputs).ok()
                };
                missing |= s.refresh() && !conflict;
            }
        } else {
            missing = true;
            for s in &mut self.sessions {
                s.inputs = None;
                s.state.synced = None;
            }
        }
        if missing && self.retries < 3 {
            self.retries += 1;
            schedule(self.window, RETRY, 2000 * u32::from(self.retries));
        } else {
            unsafe {
                let _ = KillTimer(Some(self.window), RETRY);
            }
        }
    }

    fn on_usb(&mut self) {
        let count = self.sessions.len();
        self.sessions.retain_mut(Session::on_usb);
        if self.sessions.len() != count {
            schedule(self.window, RESCAN, 900);
        }
    }

    fn active(&self) -> Option<&Session> {
        self.sessions
            .iter()
            .find(|s| Some(s.id) == self.selection)
            .or_else(|| self.sessions.iter().find(|s| s.state.status.connected))
            .or_else(|| self.sessions.first())
    }

    fn menu(&self, icon: u32) -> tray::Menu {
        let active = self.active();
        let clicked = self.sessions.iter().find(|s| s.id == icon).or(active);
        tray::Menu {
            summary: clicked.map_or_else(|| "Headset · Disconnected".into(), |s| s.summary(false)),
            can_sync: clicked.is_some_and(|s| s.state.profile.can_sync() && s.inputs.is_some()),
            selected: active.map_or(0, |s| s.id),
            devices: self.sessions.iter().map(|s| (s.id, s.name(true))).collect(),
        }
    }

    fn draw(&mut self) {
        let active = self.active().map(|s| s.id);
        let separate = prefs::separate_icons();
        let mut icons = vec![1];
        let mut result = Ok(());
        if active.is_none() {
            result = tray::render(self.window, 1, Status::default(), "Headset · Disconnected");
        }
        for s in &self.sessions {
            let id = if Some(s.id) == active {
                1
            } else if separate {
                icons.push(s.id);
                s.id
            } else {
                continue;
            };
            result = result.and(tray::render(
                self.window,
                id,
                s.state.status,
                &s.summary(true),
            ));
        }
        for &id in &self.icons {
            if !icons.contains(&id) {
                tray::remove(self.window, id);
            }
        }
        self.icons = icons;
        if let Err(error) = result {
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
        let threshold = prefs::threshold();
        for s in &mut self.sessions {
            if s.state.alert.update(s.state.status, threshold) {
                tray::notify(
                    self.window,
                    &format!("{} · Low battery", s.name(true)),
                    &format!(
                        "{}% remaining. Connect the charging cable.",
                        s.state.status.battery.unwrap()
                    ),
                );
            }
        }
    }

    fn command(&mut self, id: usize) -> Result<()> {
        match id {
            tray::REFRESH => {
                self.retries = 0;
                self.refresh(true)
            }
            tray::STARTUP => prefs::toggle_startup()?,
            tray::SYNC => {
                prefs::toggle_sync()?;
                self.refresh(false)
            }
            tray::SEPARATE if self.sessions.len() > 1 => prefs::toggle_icons()?,
            id if self.sessions.iter().any(|s| s.id as usize == id) => {
                self.selection = Some(id as u32)
            }
            tray::OFF => prefs::set_threshold(0)?,
            level if crate::core::ALERT_LEVELS.contains(&level) => {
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
            let mut menu = tray::Menu::default();
            with_app(|app| menu = app.menu(w.0 as u32));
            if let Ok(cmd) = tray::menu(window, &menu) {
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
                for s in &mut app.sessions {
                    s.sync();
                }
            }
            app.draw();
        }),
        WM_DEVICECHANGE if w.0 as u32 == DBT_DEVNODES_CHANGED => schedule(window, RESCAN, 900),
        WM_POWERBROADCAST if w.0 as u32 == PBT_APMRESUMEAUTOMATIC => {
            with_app(|app| {
                for s in &mut app.sessions {
                    s.state.discharge = Discharge::default();
                }
            });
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
                    app.refresh(false);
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
        let name = w!("Headset Gauge");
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
            app.refresh(false);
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
        with_app(|app| {
            for &id in &app.icons {
                tray::remove(window, id);
            }
        });
        APP.set(None);
        let _ = DestroyWindow(window);
        result
    }
}

fn start() -> Result<()> {
    unsafe {
        // Share the lock with HyperX Tray so an older copy cannot race mute sync.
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
