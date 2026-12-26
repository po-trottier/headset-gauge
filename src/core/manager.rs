use super::{LowAlert, Status, battery::Discharge};
use crate::devices::Profile;
use std::{
    hash::{DefaultHasher, Hash, Hasher},
    time::Instant,
};

// An HID path identifies a receiver even when two identical units are present.
pub fn device_key(profile: &Profile, path: &[u8]) -> String {
    let mut hash = DefaultHasher::new();
    path.hash(&mut hash);
    format!("SecondsPerPercent.{}.{:016x}", profile.id, hash.finish())
}

pub struct Headset {
    pub profile: &'static Profile,
    pub status: Status,
    pub alert: LowAlert,
    pub synced: Option<bool>,
    pub discharge: Discharge,
    pub rate: Option<u32>,
}

impl Headset {
    pub fn new(profile: &'static Profile, learned: Option<u32>) -> Self {
        Self {
            profile,
            status: Status::default(),
            alert: LowAlert::default(),
            synced: None,
            discharge: Discharge::default(),
            rate: profile.battery.initial_rate(learned),
        }
    }

    pub fn replace(&mut self, s: Status) {
        if !s.connected || self.status.battery != s.battery || self.status.charging != s.charging {
            self.discharge = Discharge::default();
        }
        self.status = s;
        self.synced = None;
    }

    pub fn sample(&mut self, s: Status, now: Instant) -> Option<u32> {
        let mut rate = None;
        if !s.connected || s.charging != Some(false) || s.battery.is_none() {
            self.discharge = Discharge::default();
        } else if let Some(level) = s.battery
            && let Some(seconds) =
                self.discharge
                    .sample(self.status, level, self.profile.battery.reporting_step, now)
        {
            rate = Some(self.rate.map_or(seconds, |old| (3 * old + seconds) / 4));
            self.rate = rate;
        }
        self.status = s;
        rate
    }

    pub fn battery_text(&self) -> String {
        let text = self.status.battery_text(self.rate);
        if self.profile.battery.reporting_step > 1 && self.status.battery.is_some() {
            format!("About {text}")
        } else {
            text
        }
    }
}

pub fn shared_input(profile: &Profile, mut others: impl Iterator<Item = &'static Profile>) -> bool {
    // A virtual input can represent another device from the same manufacturer.
    others.any(|p| {
        (p.brand == profile.brand && p.windows_inputs.is_empty())
            || p.windows_inputs
                .iter()
                .any(|x| profile.windows_inputs.contains(x))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::devices::profiles;
    use std::time::Duration;

    #[test]
    fn two_receivers_keep_separate_alerts_mutes_history_and_rates() {
        let p = profiles().find(|p| p.id == "hyperx.cloud-iii-s").unwrap();
        assert_ne!(device_key(p, b"one"), device_key(p, b"two"));
        assert!(shared_input(p, [p].into_iter()));
        assert!(shared_input(
            p,
            profiles().filter(|other| other.id == "hyperx.cloud-iii")
        ));
        assert!(!shared_input(
            p,
            profiles().filter(|other| other.brand != "HyperX")
        ));
        let mut a = Headset::new(p, None);
        let mut b = Headset::new(p, Some(3600));
        let now = Instant::now();
        let status = |level| Status {
            connected: true,
            battery: Some(level),
            charging: Some(false),
            muted: Some(true),
        };
        a.replace(status(22));
        a.sample(status(21), now);
        assert_eq!(
            a.sample(status(20), now + Duration::from_secs(3600)),
            Some(4140)
        );
        assert_eq!(b.rate, Some(3600));
        assert_eq!(b.status.muted, None);
        assert!(a.alert.update(a.status, 20));
        assert!(b.alert.update(status(20), 20));
        assert!(!a.alert.update(a.status, 20));
    }

    #[test]
    fn coarse_gauges_normalize_a_complete_step_and_ignore_interruptions() {
        let p = profiles().find(|p| p.battery.reporting_step == 25).unwrap();
        let mut device = Headset::new(p, None);
        let now = Instant::now();
        let s = |level| Status {
            connected: true,
            battery: Some(level),
            charging: Some(false),
            muted: None,
        };
        device.replace(s(100));
        device.sample(s(75), now);
        assert_eq!(
            device.sample(s(50), now + Duration::from_secs(25 * 1200)),
            Some(1326)
        );
        device.replace(Status::default());
        assert_eq!(
            device.sample(s(25), now + Duration::from_secs(50 * 1200)),
            None
        );
    }
}
