use super::{Field, MuteControl, Profile, Protocol};
use crate::state::Status;
use hidapi::HidDevice;
use std::{
    thread,
    time::{Duration, Instant},
};

pub const PROFILE: Profile = Profile {
    brand: "HyperX",
    model: "Cloud III S",
    vendor_id: 0x03f0,
    product_ids: &[0x02cc, 0x06be],
    usage_page: 0x01c0,
    usage: 1,
    windows_inputs: &[
        "Microphone (HyperX Cloud III S Wireless)",
        "NGENUITY - Microphone (HyperX Virtual Audio Device)",
    ],
    rated_hours: Some(120),
    rate_key: "SecondsPerPercent",
    protocol: PROTOCOL,
};

pub const PROTOCOL: Protocol = Protocol {
    battery: Some(Field::Byte(&[13, 2, 3, 0, 1], 5)),
    muted: Some(Field::Byte(&[13, 2, 3, 0, 3], 5)),
    link: Some(Field::Byte(&[13, 2, 3, 0, 12], 5)),
    charging: Some(Field::Custom(|report| {
        let value = Field::Byte(&[13, 2, 3, 0, 10], 5).read(report)?;
        charging(value).map(u8::from)
    })),
    snapshot: Some(snapshot),
    mute: Some(MuteControl {
        read: mute_state,
        set: set_mute,
    }),
    ..Protocol::INPUT_ONLY
};

fn charging(value: u8) -> Option<bool> {
    (value <= 2).then_some(value != 0)
}

fn query(control: &HidDevice, op: u8) -> Option<u8> {
    let mut buf = [0; 64];
    // Windows also queues other HID clients' replies on this handle.
    for _ in 0..64 {
        if control.read_timeout(&mut buf, 0).ok()? == 0 {
            break;
        }
    }
    let mut request = [0; 64];
    request[..6].copy_from_slice(&[12, 2, 3, 1, 0, op]);
    control.write(&request).ok()?;
    let until = Instant::now() + Duration::from_millis(450);
    while let Some(left) = until.checked_duration_since(Instant::now()) {
        let n = control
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

fn snapshot(control: &HidDevice) -> Option<Status> {
    if query(control, 2)? != 2 {
        return Some(Status::default());
    }
    Some(Status {
        connected: true,
        battery: query(control, 6).filter(|&x| x <= 100),
        charging: query(control, 0x48).and_then(charging),
        muted: mute_state(control),
    })
}

fn mute_state(control: &HidDevice) -> Option<bool> {
    query(control, 4).filter(|&x| x <= 1).map(|x| x == 1)
}

fn set_mute(control: &HidDevice, muted: bool) -> Option<bool> {
    let mut request = [0; 64];
    request[..7].copy_from_slice(&[12, 2, 3, 0, 0, 1, muted as u8]);
    control.write(&request).ok()?;
    thread::sleep(Duration::from_millis(40));
    mute_state(control)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::Event;

    #[test]
    #[ignore = "requires a powered-on Cloud III S receiver"]
    fn read_live_headset() {
        let rx = crate::headset::Receiver::open(|| {}).expect("receiver");
        assert_eq!(rx.profile.model, PROFILE.model);
        let s = rx.snapshot(Status::default()).expect("link reply");
        println!("{s:?}");
        assert!(s.connected && s.battery.is_some() && s.charging.is_some() && s.muted.is_some());
    }

    #[test]
    fn matches_both_receivers_and_requires_complete_status() {
        assert!(PROFILE.matches(0x03f0, 0x02cc, 0x01c0, 1));
        assert!(PROFILE.matches(0x03f0, 0x06be, 0x01c0, 1));
        assert!(PROFILE.can_sync());
        assert!(PROTOCOL.incomplete(Status {
            connected: true,
            ..Status::default()
        }));
        assert!(!PROTOCOL.incomplete(Status::default()));
    }

    #[test]
    fn accepts_only_known_device_notifications() {
        let event = |bytes: &[u8]| PROFILE.protocol.events(bytes).next();
        assert_eq!(event(&[13, 2, 3, 0, 1, 20]), Some(Event::Battery(20)));
        assert_eq!(event(&[13, 2, 3, 0, 3, 1]), Some(Event::Muted(true)));
        assert_eq!(event(&[13, 2, 3, 0, 10, 2]), Some(Event::Charging(true)));
        assert_eq!(event(&[13, 2, 3, 0, 10, 0]), Some(Event::Charging(false)));
        assert_eq!(event(&[13, 2, 3, 0, 10, 3]), None);
        assert_eq!(event(&[13, 2, 3, 0, 12, 0]), Some(Event::Link(false)));
        assert_eq!(event(&[13, 2, 3, 0, 3, 255]), None);
        assert_eq!(event(&[13, 2, 3, 0, 1, 101]), None);
        assert_eq!(event(&[12, 2, 3, 1, 0, 6, 20]), None);
        assert_eq!(event(&[13, 2, 3, 0, 1]), None);
    }
}
