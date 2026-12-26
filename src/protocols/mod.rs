pub mod airoha;
pub mod astro;
pub mod corsair;
#[cfg(test)]
mod fixtures;
pub mod hyperx;
pub mod razer;
pub mod sony;
pub mod steelseries;

use crate::core::Status;
use std::time::{Duration, Instant};

pub type Snapshot = fn(&dyn Io) -> Option<Status>;

pub trait Io {
    fn write(&self, request: &[u8]) -> Option<()>;
    fn read(&self, buf: &mut [u8], timeout_ms: i32) -> Option<usize>;
    fn input_report(&self, _: &mut [u8]) -> Option<()> {
        None
    }
    fn product(&self) -> Option<String> {
        None
    }
}

impl dyn Io + '_ {
    // Ignore stale replies from other clients and unrelated reports under one deadline.
    fn query<T>(&self, request: &[u8], decode: impl Fn(&[u8]) -> Option<T>) -> Option<T> {
        self.query_timeout(request, 800, decode)
    }

    fn query_timeout<T>(
        &self,
        request: &[u8],
        timeout_ms: u64,
        decode: impl Fn(&[u8]) -> Option<T>,
    ) -> Option<T> {
        let mut buf = [0; 128];
        for _ in 0..64 {
            if self.read(&mut buf, 0)? == 0 {
                break;
            }
        }
        self.write(request)?;
        let deadline = Instant::now() + Duration::from_millis(timeout_ms);
        while let Some(left) = deadline.checked_duration_since(Instant::now()) {
            let n = self.read(&mut buf, left.as_millis().max(1) as i32)?;
            if n == 0 {
                break;
            }
            if let Some(result) = decode(&buf[..n]) {
                return Some(result);
            }
        }
        None
    }
}

fn reading(percent: u8, charging: Option<bool>) -> Option<Status> {
    (percent <= 100).then_some(Status {
        connected: true,
        battery: Some(percent),
        charging,
        muted: None,
    })
}
