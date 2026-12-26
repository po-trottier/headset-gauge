use super::{Io, reading};
use crate::core::Status;

fn status(io: &dyn Io, parse: impl Fn(&[u8]) -> Option<Status>) -> Option<Status> {
    io.query(&[0, 0xb0], |r| {
        if r.first() != Some(&0xb0) {
            return None;
        }
        parse(r)
    })
}

fn seven(io: &dyn Io, step: u8) -> Option<Status> {
    status(io, |r| {
        let power = *r.get(3)?;
        if power == 0 {
            return Some(Status::default());
        }
        reading(r[2].checked_mul(step)?, Some(matches!(power, 1 | 2)))
    })
}

pub fn nova7(io: &dyn Io) -> Option<Status> {
    seven(io, 1)
}
pub fn nova7_steps(io: &dyn Io) -> Option<Status> {
    seven(io, 25)
}

pub fn nova5(io: &dyn Io) -> Option<Status> {
    status(io, |r| {
        if r.len() < 5 {
            return None;
        }
        if r[1] == 2 {
            return Some(Status::default());
        }
        reading(r[3], Some(r[4] == 1))
    })
}

pub fn omni(io: &dyn Io) -> Option<Status> {
    io.query(&[1, 0xb0], |r| {
        if !r.starts_with(&[1, 0xb0]) {
            return None;
        }
        match r.get(15)? {
            1 => Some(Status::default()),
            2 => reading(r[6], Some(true)),
            8 => reading(r[6], Some(false)),
            _ => None,
        }
    })
}
