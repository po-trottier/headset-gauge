use super::{Io, reading};
use crate::core::Status;

pub fn a50(io: &dyn Io) -> Option<Status> {
    let mut get = [0u8; 64];
    get[..6].copy_from_slice(&[2, 12, 3, 0, 6, 12]);
    io.query(&get, |r| {
        let &[2, 12, len @ 6..=61, 0, 6, 0 | 12, level, _, charging, ..] = r else {
            return None;
        };
        if usize::from(len) + 3 > r.len() {
            return None;
        }
        reading(level, Some(charging != 0))
    })
}
