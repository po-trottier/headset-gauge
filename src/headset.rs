use crate::state::{Event, Status, event};
use hidapi::{HidApi, HidDevice};
use std::{
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

pub struct Receiver {
    control: HidDevice,
    pub events: mpsc::Receiver<Event>,
}

impl Receiver {
    pub fn open(wake: impl Fn() + Send + 'static) -> Option<Self> {
        let api = HidApi::new().ok()?;
        let info = api.device_list().find(|d| {
            d.vendor_id() == 0x03f0
                && matches!(d.product_id(), 0x02cc | 0x06be)
                && d.usage_page() == 0x01c0
                && d.usage() == 1
        })?;
        // Separate handles keep the listener blocked in read even during a control query.
        let control = info.open_device(&api).ok()?;
        let listener = info.open_device(&api).ok()?;
        let (tx, events) = mpsc::channel();
        thread::spawn(move || {
            let mut buf = [0; 64];
            while let Ok(n @ 1..) = listener.read(&mut buf) {
                if let Some(value) = event(&buf[..n]) {
                    if tx.send(value).is_err() {
                        return;
                    }
                    wake();
                }
            }
            drop(tx);
            wake();
        });
        Some(Self { control, events })
    }

    fn query(&self, op: u8) -> Option<u8> {
        let mut buf = [0; 64];
        // Windows also queues other HID clients' replies on this handle.
        for _ in 0..64 {
            if self.control.read_timeout(&mut buf, 0).ok()? == 0 {
                break;
            }
        }
        let mut request = [0; 64];
        request[..6].copy_from_slice(&[12, 2, 3, 1, 0, op]);
        self.control.write(&request).ok()?;
        let until = Instant::now() + Duration::from_millis(450);
        while let Some(left) = until.checked_duration_since(Instant::now()) {
            let n = self
                .control
                .read_timeout(&mut buf, left.as_millis() as i32)
                .ok()?;
            if n == 0 {
                break;
            }
            if n >= 7 && buf[..6] == request[..6] {
                return (buf[6] != 255).then_some(buf[6]);
            }
        }
        None
    }

    pub fn snapshot(&self) -> Option<Status> {
        if self.query(2)? != 2 {
            return Some(Status::default());
        }
        Some(Status {
            connected: true,
            battery: self.query(6).filter(|&x| x <= 100),
            charging: self.query(0x48).filter(|&x| x <= 2).map(|x| x != 0),
            muted: self.mute_state(),
        })
    }

    pub fn mute_state(&self) -> Option<bool> {
        self.query(4).filter(|&x| x <= 1).map(|x| x == 1)
    }

    pub fn set_mute(&self, muted: bool) -> Option<bool> {
        let mut request = [0; 64];
        request[..7].copy_from_slice(&[12, 2, 3, 0, 0, 1, muted as u8]);
        self.control.write(&request).ok()?;
        thread::sleep(Duration::from_millis(40));
        self.mute_state()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires a powered-on Cloud III S receiver"]
    fn read_live_headset() {
        let rx = Receiver::open(|| {}).expect("receiver");
        let s = rx.snapshot().expect("link reply");
        println!("{s:?}");
        assert!(s.connected && s.battery.is_some() && s.charging.is_some() && s.muted.is_some());
    }
}
