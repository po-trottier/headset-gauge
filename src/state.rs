use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Link(bool),
    Battery(u8),
    Charging(bool),
    Muted(bool),
}

pub fn event(report: &[u8]) -> Option<Event> {
    use Event::*;
    let &[0x0d, 2, 3, 0, kind, value, ..] = report else {
        return None;
    };
    Some(match kind {
        1 if value <= 100 => Battery(value),
        3 if value <= 1 => Muted(value == 1),
        10 if value <= 2 => Charging(value != 0),
        12 if value <= 1 => Link(value == 1),
        _ => return None,
    })
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Status {
    pub connected: bool,
    pub battery: Option<u8>,
    pub charging: Option<bool>,
    pub muted: Option<bool>,
}

impl Status {
    pub fn low(&self) -> bool {
        self.battery.is_some_and(|v| v <= 20) && self.charging == Some(false)
    }

    pub fn battery_text(&self, seconds_per_percent: u32) -> String {
        if !self.connected {
            return "Disconnected".into();
        }
        let mut text = self
            .battery
            .map_or_else(|| "Battery unknown".into(), |b| format!("{b}%"));
        if self.charging == Some(true) {
            text.push_str(if self.battery == Some(100) {
                " · Full"
            } else {
                " · Charging"
            });
        } else if self.low() {
            text.push_str(" · Low battery");
        }
        if self.charging == Some(false)
            && let Some(level @ 1..=100) = self.battery
        {
            let seconds = u32::from(level) * seconds_per_percent;
            match seconds {
                0..3600 => text.push_str("\nLess than 1 hour left"),
                3600..5400 => text.push_str("\nAbout 1 hour left"),
                _ => text.push_str(&format!("\nAbout {} hours left", (seconds + 1800) / 3600)),
            }
        }
        text
    }
}

// HyperX rates the 2.4 GHz receiver at up to 120 hours per charge.
pub const RATED_SECONDS_PER_PERCENT: u32 = 120 * 3600 / 100;
pub const VALID_SECONDS_PER_PERCENT: std::ops::RangeInclusive<u32> = 300..=10_800;

#[derive(Default)]
pub struct Discharge {
    last_drop: Option<Instant>,
}

impl Discharge {
    pub fn sample(&mut self, previous: Status, level: u8, now: Instant) -> Option<u32> {
        if !previous.connected || previous.charging != Some(false) {
            self.last_drop = None;
            return None;
        }
        if previous.battery == Some(level) {
            return None;
        }
        // Only time whole percentage points between consecutive downward events.
        if previous.battery.and_then(|b| b.checked_sub(1)) != Some(level) {
            self.last_drop = None;
            return None;
        }
        let start = self.last_drop.replace(now)?;
        let seconds = u32::try_from(now.duration_since(start).as_secs()).ok()?;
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

// Only a new mute transition can authorize unmuting. At startup or after a
// reconnect, any existing mute wins.
pub fn sync_target(hardware: bool, inputs: &[bool], previous: Option<bool>) -> bool {
    match previous {
        Some(true) => hardware && inputs.iter().all(|&m| m),
        _ => hardware || inputs.iter().any(|&m| m),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_known_device_notifications() {
        assert_eq!(event(&[13, 2, 3, 0, 1, 20]), Some(Event::Battery(20)));
        assert_eq!(event(&[13, 2, 3, 0, 3, 1]), Some(Event::Muted(true)));
        assert_eq!(event(&[13, 2, 3, 0, 10, 2]), Some(Event::Charging(true)));
        assert_eq!(event(&[13, 2, 3, 0, 12, 0]), Some(Event::Link(false)));
        assert_eq!(event(&[13, 2, 3, 0, 3, 255]), None);
        assert_eq!(event(&[13, 2, 3, 0, 1, 101]), None);
        assert_eq!(event(&[12, 2, 3, 1, 0, 6, 20]), None);
        assert_eq!(event(&[13, 2, 3, 0, 1]), None);
    }

    #[test]
    fn estimates_only_connected_battery_time() {
        let mut s = Status {
            connected: true,
            battery: Some(98),
            charging: Some(false),
            muted: None,
        };
        assert_eq!(
            s.battery_text(RATED_SECONDS_PER_PERCENT),
            "98%\nAbout 118 hours left"
        );
        s.battery = Some(20);
        assert_eq!(
            s.battery_text(3600),
            "20% · Low battery\nAbout 20 hours left"
        );
        s.battery = Some(1);
        assert!(s.battery_text(1800).ends_with("\nLess than 1 hour left"));
        assert!(s.battery_text(3600).ends_with("\nAbout 1 hour left"));
        s.charging = Some(true);
        assert_eq!(s.battery_text(3600), "1% · Charging");
        s.charging = None;
        assert_eq!(s.battery_text(3600), "1%");
        assert_eq!(Status::default().battery_text(3600), "Disconnected");
    }

    #[test]
    fn times_only_complete_discharge_intervals() {
        let mut d = Discharge::default();
        let start = Instant::now();
        let mut s = Status {
            connected: true,
            charging: Some(false),
            battery: Some(90),
            muted: None,
        };
        let mut sample = |level, minutes: u64, charging| {
            s.charging = Some(charging);
            let result = d.sample(
                s,
                level,
                start + std::time::Duration::from_secs(minutes * 60),
            );
            s.battery = Some(level);
            result
        };
        assert_eq!(sample(89, 10, false), None);
        assert_eq!(sample(89, 20, false), None);
        assert_eq!(sample(88, 70, false), Some(3600));
        assert_eq!(sample(87, 71, false), None);
        assert_eq!(sample(85, 90, false), None);
        assert_eq!(sample(84, 125, false), None);
        assert_eq!(sample(83, 155, true), None);
        assert_eq!(sample(82, 175, false), None);
        assert_eq!(sample(81, 400, false), None);
    }

    #[test]
    fn alerts_once_at_twenty_and_waits_for_charging_state() {
        let mut alert = LowAlert::default();
        let mut s = Status {
            connected: true,
            battery: Some(20),
            ..Default::default()
        };
        assert!(!alert.update(s, 20));
        s.charging = Some(false);
        s.battery = Some(21);
        assert!(!alert.update(s, 20));
        s.battery = Some(20);
        assert!(alert.update(s, 20));
        assert!(!alert.update(Status::default(), 20));
        s.battery = Some(19);
        assert!(!alert.update(s, 20));
        s.charging = Some(true);
        assert!(!alert.update(s, 20));
        s.charging = Some(false);
        assert!(!alert.update(s, 0));
        assert!(!alert.update(s, 10));
        assert!(alert.update(s, 30));
    }

    #[test]
    fn notification_levels_are_inclusive_and_independent_of_icon_color() {
        for level in ALERT_LEVELS {
            let level = level as u8;
            let mut alert = LowAlert::default();
            let mut s = Status {
                connected: true,
                battery: Some(level + 1),
                charging: Some(false),
                muted: None,
            };
            assert!(!alert.update(s, level));
            s.battery = Some(level);
            assert!(alert.update(s, level));
            assert_eq!(s.low(), level <= 20);
            assert!(!alert.update(s, level));
        }
    }

    #[test]
    fn sync_is_bidirectional_but_reconnect_never_unmutes() {
        assert!(sync_target(true, &[false, false], None));
        assert!(sync_target(false, &[true, false], None));
        assert!(sync_target(true, &[false, false], Some(false)));
        assert!(sync_target(false, &[false, true], Some(false)));
        assert!(!sync_target(false, &[true, true], Some(true)));
        assert!(!sync_target(true, &[false, true], Some(true)));
    }
}
