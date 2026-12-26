use crate::{
    core::{Event, Status},
    devices::{Profile, profiles},
    protocols::Io,
    windows::hid,
};
use hidapi::{HidApi, HidDevice};
use std::{
    ffi::CString,
    fs::File,
    sync::mpsc::{self, RecvTimeoutError},
    thread,
    time::{Duration, Instant},
};

pub struct Discovery {
    api: HidApi,
    pub found: Vec<(&'static Profile, CString)>,
}

impl Discovery {
    pub fn scan() -> Option<Self> {
        let api = HidApi::new().ok()?;
        let mut found = Vec::new();
        for device in api.device_list() {
            let path = device.path();
            if let Some(profile) = profiles().find(|p| {
                p.usb.matches(
                    device.vendor_id(),
                    device.product_id(),
                    device.usage_page(),
                    device.usage(),
                    device.interface_number(),
                    || hid::lengths(path),
                )
            }) {
                found.push((profile, path.to_owned()));
            }
        }
        found.sort_unstable_by(|a, b| a.1.cmp(&b.1));
        found.dedup_by(|a, b| a.1 == b.1);
        Some(Self { api, found })
    }

    pub fn open(
        &self,
        profile: &'static Profile,
        path: &CString,
        wake: impl Fn() + Send + 'static,
    ) -> Option<Receiver> {
        let protocol = profile.protocol;
        let open = || self.api.open_path(path).ok();
        let device = open()?;
        let (tx, events) = mpsc::channel();
        let mut control = None;
        let mut refresh = None;
        if let (Some(seconds), Some(snapshot)) = (protocol.poll_seconds, protocol.snapshot) {
            let input = if protocol.get_input_report {
                Some(File::open(path.to_str().ok()?).ok()?)
            } else {
                None
            };
            let io = Port { device, input };
            let (requests, rx) = mpsc::sync_channel(1);
            refresh = Some(requests);
            thread::spawn(move || {
                let interval = Duration::from_secs(seconds.max(protocol.minimum_seconds));
                loop {
                    let started = Instant::now();
                    let status = snapshot(&io).unwrap_or_default();
                    if tx.send(Update::Sample(status)).is_err() {
                        return;
                    }
                    wake();
                    loop {
                        match rx.recv_timeout(interval.saturating_sub(started.elapsed())) {
                            Err(RecvTimeoutError::Disconnected) => return,
                            Ok(()) if started.elapsed().as_secs() < protocol.minimum_seconds => {
                                continue;
                            }
                            _ => break,
                        }
                    }
                }
            });
        } else {
            if protocol.snapshot.is_some() || protocol.mute.is_some() {
                control = Some(Port {
                    device: open()?,
                    input: None,
                });
            }
            thread::spawn(move || {
                let mut buf = vec![0; protocol.report_len];
                while let Ok(n @ 1..) = device.read(&mut buf) {
                    let mut sent = false;
                    for event in protocol.events(&buf[..n]) {
                        if tx.send(Update::Change(event)).is_err() {
                            return;
                        }
                        sent = true;
                    }
                    if sent {
                        wake();
                    }
                }
                drop(tx);
                wake();
            });
        }
        Some(Receiver {
            profile,
            path: path.clone(),
            control,
            events,
            refresh,
        })
    }
}

struct Port {
    device: HidDevice,
    input: Option<File>,
}
impl Io for Port {
    fn write(&self, req: &[u8]) -> Option<()> {
        (self.device.write(req).ok()? >= req.len()).then_some(())
    }
    fn read(&self, buf: &mut [u8], ms: i32) -> Option<usize> {
        self.device.read_timeout(buf, ms).ok()
    }
    fn input_report(&self, buf: &mut [u8]) -> Option<()> {
        hid::get_input(self.input.as_ref()?, buf)
    }
    fn product(&self) -> Option<String> {
        hid::product(self.input.as_ref()?)
    }
}

pub enum Update {
    Change(Event),
    Sample(Status),
}
pub struct Receiver {
    pub profile: &'static Profile,
    pub path: CString,
    control: Option<Port>,
    pub events: mpsc::Receiver<Update>,
    refresh: Option<mpsc::SyncSender<()>>,
}

impl Receiver {
    pub fn snapshot(&self, previous: Status) -> Option<Status> {
        if let Some(refresh) = &self.refresh {
            let _ = refresh.try_send(());
            return Some(previous);
        }
        match self.profile.protocol.snapshot {
            Some(read) => read(self.control.as_ref()?),
            None => Some(previous),
        }
    }

    pub fn confirmed_mute(&self, muted: bool) -> Option<bool> {
        match self.profile.protocol.mute {
            Some(control) if !muted => (control.read)(self.control.as_ref()?),
            _ => Some(muted),
        }
    }

    pub fn set_mute(&self, muted: bool) -> Option<bool> {
        (self.profile.protocol.mute?.set)(self.control.as_ref()?, muted)
    }
}

#[cfg(test)]
pub fn simulated(profile: &'static Profile) -> (mpsc::Sender<Update>, Receiver) {
    let (tx, events) = mpsc::channel();
    (
        tx,
        Receiver {
            profile,
            path: CString::new(profile.id).unwrap(),
            control: None,
            refresh: None,
            events,
        },
    )
}

#[cfg(test)]
pub fn test_cloud() -> Option<Receiver> {
    let scan = Discovery::scan()?;
    let (p, path) = scan
        .found
        .iter()
        .find(|(p, _)| p.id == "hyperx.cloud-iii-s")?;
    scan.open(p, path, || {})
}
