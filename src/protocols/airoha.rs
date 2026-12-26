use super::{Io, reading};
use crate::core::Status;
use std::{thread, time::Duration};

pub fn maxwell(io: &dyn Io) -> Option<Status> {
    // A disconnected Maxwell dongle can keep its last battery reply.
    if io
        .product()
        .is_some_and(|p| p.trim_end().to_ascii_lowercase().ends_with("dongle"))
    {
        return Some(Status::default());
    }
    race(io)
}

// RACE 0x0cd6 can span several input reports or share one with an acknowledgement.
pub fn race(io: &dyn Io) -> Option<Status> {
    let mut request = [0u8; 62];
    request[..10].copy_from_slice(&[6, 7, 0x80, 5, 0x5a, 3, 0, 0xd6, 0x0c, 0]);
    io.write(&request)?;
    let mut stream = Vec::new();
    for _ in 0..10 {
        thread::sleep(Duration::from_millis(60));
        let mut report = [0u8; 62];
        report[0] = 7;
        io.input_report(&mut report)?;
        if report[0] != 7 {
            continue;
        }
        stream.extend_from_slice(report.get(3..3 + usize::from(report[1]))?);
        while stream.len() >= 4 {
            if stream[0] != 5 {
                return None;
            }
            let end = 4 + usize::from(u16::from_le_bytes([stream[2], stream[3]]));
            if end > stream.len() {
                break;
            }
            if let [5, 0x5d, _, 0, 0xd6, 0x0c, 0, 0, level, ..] = stream[..end] {
                return reading(level, None);
            }
            stream.drain(..end);
        }
    }
    None
}
