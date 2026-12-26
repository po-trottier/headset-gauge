mod audeze;
mod corsair;
#[cfg(test)]
mod example;
mod hyperx;
mod logitech;
mod razer;
mod sony;
mod steelseries;
mod turtle_beach;

use crate::core::{Event, Status, battery::BatteryProfile};
use crate::protocols::{Io, Snapshot};

pub fn profiles() -> impl Iterator<Item = &'static Profile> {
    [
        hyperx::PROFILES,
        logitech::PROFILES,
        audeze::PROFILES,
        corsair::PROFILES,
        razer::PROFILES,
        sony::PROFILES,
        steelseries::PROFILES,
        turtle_beach::PROFILES,
    ]
    .into_iter()
    .flatten()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Collection {
    Usage(u16, u16),
    Interface { number: i32, output: u16 },
    Reports { input: u16, output: u16 },
    Page { page: u16, input: u16, output: u16 },
}

#[derive(Clone, Copy)]
pub struct Usb {
    pub vendor: u16,
    pub products: &'static [u16],
    pub collection: Collection,
}

impl Usb {
    pub const fn new(vendor: u16, products: &'static [u16], collection: Collection) -> Self {
        Self {
            vendor,
            products,
            collection,
        }
    }
    pub fn matches(
        &self,
        vendor: u16,
        product: u16,
        page: u16,
        usage: u16,
        interface: i32,
        sizes: impl FnOnce() -> Option<(u16, u16)>,
    ) -> bool {
        self.vendor == vendor
            && self.products.contains(&product)
            && match self.collection {
                Collection::Usage(p, u) => page == p && usage == u,
                Collection::Interface { number, output } => {
                    interface == number
                        && page >= 0xff00
                        && sizes().is_some_and(|(_, out)| out == output)
                }
                Collection::Reports { input, output } => sizes() == Some((input, output)),
                Collection::Page {
                    page: p,
                    input,
                    output,
                } => page == p && sizes() == Some((input, output)),
            }
    }
}

#[derive(Clone, Copy)]
pub struct Profile {
    pub id: &'static str,
    pub brand: &'static str,
    pub model: &'static str,
    pub usb: Usb,
    pub windows_inputs: &'static [&'static str],
    pub legacy_rate: Option<&'static str>,
    pub battery: BatteryProfile,
    pub protocol: Protocol,
}

impl Profile {
    pub const fn with_input_report(mut self) -> Self {
        self.protocol.get_input_report = true;
        self
    }
    pub const fn with_minimum_interval(mut self, seconds: u64) -> Self {
        self.protocol.minimum_seconds = seconds;
        self
    }
    pub const fn monitor(
        id: &'static str,
        brand: &'static str,
        model: &'static str,
        usb: Usb,
        battery: BatteryProfile,
        read: Snapshot,
    ) -> Self {
        Self {
            id,
            brand,
            model,
            usb,
            battery,
            windows_inputs: &[],
            legacy_rate: None,
            protocol: Protocol {
                snapshot: Some(read),
                poll_seconds: Some(300),
                ..Protocol::INPUT_ONLY
            },
        }
    }

    pub fn can_sync(&self) -> bool {
        self.protocol.mute.is_some() && !self.windows_inputs.is_empty()
    }
}

#[derive(Clone, Copy)]
pub enum Field {
    Byte(&'static [u8], usize),
    Bit(&'static [u8], usize, u8),
    Custom(fn(&[u8]) -> Option<u8>),
}

impl Field {
    pub fn read(self, report: &[u8]) -> Option<u8> {
        match self {
            Self::Byte(prefix, offset) if report.starts_with(prefix) => report.get(offset).copied(),
            Self::Bit(prefix, index, bit) => Self::Byte(prefix, index)
                .read(report)?
                .checked_shr(u32::from(bit))
                .map(|x| x & 1),
            Self::Byte(..) => None,
            Self::Custom(decode) => decode(report),
        }
    }
}

#[derive(Clone, Copy)]
pub struct MuteControl {
    pub read: fn(&dyn Io) -> Option<bool>,
    pub set: fn(&dyn Io, bool) -> Option<bool>,
}

#[derive(Clone, Copy)]
pub struct Protocol {
    pub report_len: usize,
    pub link: Option<Field>,
    pub battery: Option<Field>,
    pub charging: Option<Field>,
    pub muted: Option<Field>,
    pub snapshot: Option<Snapshot>,
    pub poll_seconds: Option<u64>,
    pub minimum_seconds: u64,
    pub get_input_report: bool,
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
        poll_seconds: None,
        minimum_seconds: 5,
        get_input_report: false,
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
    fn profiles_have_unique_ids_and_unambiguous_receivers() {
        let mut ids = HashSet::new();
        let mut receivers = HashSet::new();
        let mut models = HashSet::new();
        let mut brands = HashSet::new();
        for p in profiles() {
            assert!(ids.insert(p.id) && !p.id.is_empty());
            assert!(!p.usb.products.is_empty() && p.usb.vendor != 0);
            assert!((1..=100).contains(&p.battery.reporting_step));
            assert_ne!(p.battery.rated_hours, Some(0));
            assert_ne!(p.battery.charge_minutes, Some(0));
            assert!(p.protocol.report_len > 0);
            if let Some(interval) = p.protocol.poll_seconds {
                assert!(interval >= p.protocol.minimum_seconds && interval > 0);
                assert!(p.protocol.snapshot.is_some());
                assert!(p.protocol.mute.is_none() && p.windows_inputs.is_empty());
            }
            for &pid in p.usb.products {
                assert!(
                    receivers.insert((p.usb.vendor, pid)),
                    "Duplicate receiver for {}",
                    p.id
                );
            }
            models.insert((p.brand, p.model));
            brands.insert(p.brand);
        }
        println!(
            "{} brands, {} models, {} profiles, {} USB IDs",
            brands.len(),
            models.len(),
            ids.len(),
            receivers.len()
        );
    }

    #[test]
    fn reject_wrong_interfaces_report_lengths_and_invalid_bits() {
        let usb = Usb::new(
            1,
            &[2],
            Collection::Interface {
                number: 5,
                output: 64,
            },
        );
        assert!(usb.matches(1, 2, 0xff00, 0, 5, || Some((64, 64))));
        assert!(!usb.matches(1, 2, 0xff00, 0, 4, || Some((64, 64))));
        assert!(!usb.matches(1, 2, 1, 0, 5, || Some((64, 64))));
        assert!(!usb.matches(1, 2, 0xff00, 0, 5, || None));
        let usb = Usb::new(
            1,
            &[2],
            Collection::Page {
                page: 0xff13,
                input: 62,
                output: 62,
            },
        );
        assert!(!usb.matches(1, 2, 0xff13, 0, 0, || Some((62, 64))));
        assert!(usb.matches(1, 2, 0xff13, 0, 0, || Some((62, 62))));
        assert_eq!(Field::Bit(&[1], 1, 4).read(&[1, 0x10]), Some(1));
        assert_eq!(Field::Bit(&[1], 1, 8).read(&[1, 0x10]), None);
    }
}
