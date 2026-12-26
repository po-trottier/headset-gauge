use super::{Io, reading};
use crate::core::Status;
use std::{thread, time::Duration};

fn frame(direction: u8, class: u8) -> [u8; 64] {
    let mut bytes = [0u8; 64];
    bytes[0] = 2;
    bytes[2] = 0x60;
    bytes[6] = 4;
    bytes[9] = direction;
    bytes[10] = class;
    bytes[62] = bytes[..62].iter().fold(0, |a, b| a ^ b);
    bytes
}

// The receiver needs this handshake. Frequent requests may interrupt its radio link.
pub fn blackshark_v3(io: &dyn Io) -> Option<Status> {
    for (dir, class) in [(0, 2), (0, 0x2a), (0x80, 0x2a)] {
        io.write(&frame(dir, class))?;
    }
    thread::sleep(Duration::from_millis(250));
    io.query(&frame(0x80, 0x21), |r| {
        if r.len() < 15 || r[0] != 2 || r[2] != 0x60 || r[10] != 0x21 {
            return None;
        }
        if r[13] == 255 {
            return Some(Status::default());
        }
        reading(r[13], Some(r[14] != 0))
    })
}
