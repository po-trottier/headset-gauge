use super::Status;
use std::time::Instant;

#[derive(Clone, Copy, Debug)]
pub struct BatteryProfile {
    pub rated_hours: Option<u16>,
    pub charge_minutes: Option<u16>,
    pub reporting_step: u8,
}
impl BatteryProfile {
    pub const DEFAULT: Self = Self {
        rated_hours: None,
        charge_minutes: None,
        reporting_step: 1,
    };
    pub const fn hours(hours: u16) -> Self {
        Self {
            rated_hours: Some(hours),
            ..Self::DEFAULT
        }
    }
    pub fn initial_rate(self, learned: Option<u32>) -> Option<u32> {
        learned
            .filter(|x| VALID_SECONDS_PER_PERCENT.contains(x))
            .or_else(|| self.rated_hours.map(|hours| u32::from(hours) * 3600 / 100))
    }
}
pub const VALID_SECONDS_PER_PERCENT: std::ops::RangeInclusive<u32> = 300..=10_800;

#[derive(Default)]
pub struct Discharge {
    last_drop: Option<Instant>,
}

impl Discharge {
    pub fn sample(&mut self, previous: Status, level: u8, step: u8, now: Instant) -> Option<u32> {
        if !previous.connected || previous.charging != Some(false) {
            self.last_drop = None;
            return None;
        }
        if previous.battery == Some(level) {
            return None;
        }
        // Only measure one complete gauge step, including coarse 25% gauges.
        if step == 0 || previous.battery.and_then(|b| b.checked_sub(step)) != Some(level) {
            self.last_drop = None;
            return None;
        }
        let start = self.last_drop.replace(now)?;
        let seconds = u32::try_from(now.duration_since(start).as_secs()).ok()? / u32::from(step);
        // Ignore brief gauge corrections and long gaps from missed reports.
        VALID_SECONDS_PER_PERCENT
            .contains(&seconds)
            .then_some(seconds)
    }
}

pub const ALERT_LEVELS: [usize; 5] = [10, 20, 30, 40, 50];

#[derive(Default)]
pub struct LowAlert(bool);

impl LowAlert {
    pub fn update(&mut self, status: Status, threshold: u8) -> bool {
        if threshold == 0
            || status.charging == Some(true)
            || status.battery.is_some_and(|v| v > threshold)
        {
            self.0 = false;
            return false;
        }
        if status.battery.is_some() && status.charging == Some(false) && !self.0 {
            self.0 = true;
            return true;
        }
        false
    }
}
