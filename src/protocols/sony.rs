use super::{Io, reading};
use crate::core::Status;
use std::sync::atomic::{AtomicU16, Ordering};

fn sum(bytes: &[u8]) -> u8 {
    bytes.iter().copied().fold(0, u8::wrapping_add)
}

pub fn inzone(io: &dyn Io) -> Option<Status> {
    static NEXT: AtomicU16 = AtomicU16::new(2);
    // Unsolicited updates use transaction 1.
    let tid = NEXT.fetch_add(1, Ordering::Relaxed).max(2).to_le_bytes();
    let mut frame = [0u8; 64];
    frame[..13].copy_from_slice(&[2, 12, 1, 0, 0xfc, 8, 0x96, 0xc3, 0x41, 4, 1, tid[0], tid[1]]);
    frame[13] = sum(&frame[6..13]);
    io.query(&frame, |r| {
        let &[
            2,
            len @ 14..=62,
            4,
            255,
            _,
            0,
            0x96,
            0xc3,
            0x14,
            4,
            0x10 | 0xa0,
            lo,
            hi,
            charger,
            percent,
            ..,
        ] = r
        else {
            return None;
        };
        let end = usize::from(len) + 1;
        if [lo, hi] != tid || *r.get(end)? != sum(&r[5..end]) {
            return None;
        }
        if percent == 255 {
            return Some(Status::default());
        }
        reading(percent, Some(charger != 0))
    })
}
