use super::{Io, reading};
use crate::core::Status;

fn property(io: &dyn Io, id: u8) -> Option<u16> {
    let mut request = [0u8; 65];
    request[..5].copy_from_slice(&[0, 2, 9, 2, id]);
    io.query(&request, |r| {
        let &[1, 1, 2, 0, lo, hi, ..] = r else {
            return None;
        };
        let v = u16::from_le_bytes([lo, hi]);
        match id {
            0x0f if (10..=1000).contains(&v) => Some(v),
            0x10 if (1..=3).contains(&v) => Some(v),
            _ => None,
        }
    })
}

pub fn void_v2(io: &dyn Io) -> Option<Status> {
    let level = property(io, 0x0f)? / 10;
    reading(level as u8, property(io, 0x10).map(|state| state != 2))
}
