use super::{Io, reading};
use crate::core::Status;
use crate::devices::{Field, MuteControl, Protocol};
use std::{thread, time::Duration};

pub const CLOUD_III_S: Protocol = Protocol {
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

fn query(control: &dyn Io, op: u8) -> Option<u8> {
    let mut request = [0; 64];
    request[..6].copy_from_slice(&[12, 2, 3, 1, 0, op]);
    control
        .query_timeout(&request, 450, |r| {
            r.strip_prefix(&request[..6])?.first().copied()
        })
        .filter(|v| *v != 255)
}

fn snapshot(control: &dyn Io) -> Option<Status> {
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

fn mute_state(control: &dyn Io) -> Option<bool> {
    query(control, 4).filter(|&x| x <= 1).map(|x| x == 1)
}

fn set_mute(control: &dyn Io, muted: bool) -> Option<bool> {
    let mut request = [0; 64];
    request[..7].copy_from_slice(&[12, 2, 3, 0, 0, 1, muted as u8]);
    control.write(&request)?;
    thread::sleep(Duration::from_millis(40));
    mute_state(control)
}

pub fn cloud_iii(io: &dyn Io) -> Option<Status> {
    let query = |command, offset: usize| {
        let mut req = [0u8; 62];
        req[..2].copy_from_slice(&[0x66, command]);
        io.query(&req, |r| {
            (r.len() >= 5 && r.starts_with(&req[..2])).then(|| r[offset])
        })
    };
    if query(0x82, 2)? == 0 {
        return Some(Status::default());
    }
    let charging = query(0x8a, 2).filter(|v| *v <= 1).map(|v| v == 1);
    reading(query(0x89, 4)?, charging)
}
