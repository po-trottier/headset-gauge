mod cloud_iii_s;
#[cfg(test)]
mod example;

use crate::state::{Event, Status};
use hidapi::HidDevice;

// First matching profile with an accessible HID collection wins.
pub static PROFILES: &[Profile] = &[cloud_iii_s::PROFILE];

pub struct Profile {
    pub brand: &'static str,
    pub model: &'static str,
    pub vendor_id: u16,
    pub product_ids: &'static [u16],
    pub usage_page: u16,
    pub usage: u16,
    pub windows_inputs: &'static [&'static str],
    pub rate_key: &'static str,
    pub rated_hours: Option<u16>,
    pub protocol: Protocol,
}

impl Profile {
    pub fn matches(&self, vendor: u16, product: u16, page: u16, usage: u16) -> bool {
        self.vendor_id == vendor
            && self.product_ids.contains(&product)
            && self.usage_page == page
            && self.usage == usage
    }

    pub fn can_sync(&self) -> bool {
        self.protocol.mute.is_some() && !self.windows_inputs.is_empty()
    }
}

#[derive(Clone, Copy)]
pub enum Field {
    Byte(&'static [u8], usize),
    Custom(fn(&[u8]) -> Option<u8>),
}

impl Field {
    fn read(self, report: &[u8]) -> Option<u8> {
        match self {
            Self::Byte(prefix, offset) if report.starts_with(prefix) => report.get(offset).copied(),
            Self::Byte(..) => None,
            Self::Custom(decode) => decode(report),
        }
    }
}

#[derive(Clone, Copy)]
pub struct MuteControl {
    pub read: fn(&HidDevice) -> Option<bool>,
    pub set: fn(&HidDevice, bool) -> Option<bool>,
}

#[derive(Clone, Copy)]
pub struct Protocol {
    pub report_len: usize,
    pub link: Option<Field>,
    pub battery: Option<Field>,
    pub charging: Option<Field>,
    pub muted: Option<Field>,
    pub snapshot: Option<fn(&HidDevice) -> Option<Status>>,
    pub mute: Option<MuteControl>,
}

impl Protocol {
    pub const INPUT_ONLY: Self = Self {
        report_len: 64,
        link: None,
        battery: None,
        charging: None,
        muted: None,
        snapshot: None,
        mute: None,
    };

    pub fn events(&self, report: &[u8]) -> impl Iterator<Item = Event> {
        let read = |field: Option<Field>| field?.read(report);
        let flag = |field| read(field).filter(|&b| b <= 1).map(|b| b == 1);
        let link = flag(self.link);
        [
            link.map(Event::Link),
            flag(self.charging).map(Event::Charging),
            read(self.battery).filter(|&b| b <= 100).map(Event::Battery),
            flag(self.muted).map(Event::Muted),
        ]
        .into_iter()
        .flatten()
        .filter(move |event| link != Some(false) || matches!(event, Event::Link(_)))
    }

    pub fn incomplete(&self, s: Status) -> bool {
        self.snapshot.is_some()
            && s.connected
            && ((self.battery.is_some() && s.battery.is_none())
                || (self.charging.is_some() && s.charging.is_none())
                || (self.muted.is_some() && s.muted.is_none()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn profiles_have_unique_interfaces_and_separate_battery_history() {
        let mut interfaces = HashSet::new();
        let mut keys = HashSet::new();
        for p in PROFILES {
            assert!(!p.product_ids.is_empty());
            assert!(p.protocol.report_len > 0);
            assert!(p.rate_key.starts_with("SecondsPerPercent"));
            assert!(
                keys.insert(p.rate_key.to_lowercase()),
                "Duplicate rate key for {}",
                p.model
            );
            for id in p.product_ids {
                assert!(
                    interfaces.insert((p.vendor_id, id, p.usage_page, p.usage)),
                    "Duplicate HID collection for {}",
                    p.model
                );
            }
        }
    }
}
