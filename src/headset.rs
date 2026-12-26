use crate::{
    devices::{PROFILES, Profile},
    state::{Event, Status},
};
use hidapi::{HidApi, HidDevice};
use std::{sync::mpsc, thread};

pub struct Receiver {
    pub profile: &'static Profile,
    control: Option<HidDevice>,
    pub events: mpsc::Receiver<Event>,
}

impl Receiver {
    pub fn open(wake: impl Fn() + Send + 'static) -> Option<Self> {
        let api = HidApi::new().ok()?;
        let (profile, control, listener) = PROFILES.iter().find_map(|profile| {
            api.device_list()
                .filter(|d| {
                    profile.matches(d.vendor_id(), d.product_id(), d.usage_page(), d.usage())
                })
                .find_map(|info| {
                    let listener = info.open_device(&api).ok()?;
                    // Only protocols that issue commands need a second handle.
                    let protocol = &profile.protocol;
                    let control = if protocol.snapshot.is_some() || protocol.mute.is_some() {
                        Some(info.open_device(&api).ok()?)
                    } else {
                        None
                    };
                    Some((profile, control, listener))
                })
        })?;
        let (tx, events) = mpsc::channel();
        thread::spawn(move || {
            let mut buf = vec![0; profile.protocol.report_len];
            while let Ok(n @ 1..) = listener.read(&mut buf) {
                let mut sent = false;
                for event in profile.protocol.events(&buf[..n]) {
                    if tx.send(event).is_err() {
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
        Some(Self {
            profile,
            control,
            events,
        })
    }

    pub fn snapshot(&self, previous: Status) -> Option<Status> {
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
