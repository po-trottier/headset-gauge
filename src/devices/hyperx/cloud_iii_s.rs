use crate::devices::{Collection, Profile, Usb};
use crate::{core::battery::BatteryProfile, protocols::hyperx};

pub const PROFILE: Profile = Profile {
    id: "hyperx.cloud-iii-s",
    legacy_rate: Some("SecondsPerPercent"),
    brand: "HyperX",
    model: "Cloud III S",
    usb: Usb::new(0x03f0, &[0x02cc, 0x06be], Collection::Usage(0x01c0, 1)),
    windows_inputs: &[
        "Microphone (HyperX Cloud III S Wireless)",
        "NGENUITY - Microphone (HyperX Virtual Audio Device)",
    ],
    battery: BatteryProfile {
        charge_minutes: Some(300),
        ..BatteryProfile::hours(120)
    },
    protocol: hyperx::CLOUD_III_S,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{Event, Status};
    use hyperx::CLOUD_III_S as PROTOCOL;

    #[test]
    fn matches_both_receivers_and_requires_complete_status() {
        assert!(PROFILE.usb.matches(0x03f0, 0x02cc, 0x01c0, 1, 0, || None));
        assert!(PROFILE.usb.matches(0x03f0, 0x06be, 0x01c0, 1, 0, || None));
        assert!(PROFILE.can_sync());
        assert!(PROTOCOL.incomplete(Status {
            connected: true,
            ..Status::default()
        }));
        assert!(!PROTOCOL.incomplete(Status::default()));
    }

    #[test]
    fn accepts_only_known_device_notifications() {
        let event = |bytes: &[u8]| PROFILE.protocol.events(bytes).next();
        assert_eq!(event(&[13, 2, 3, 0, 1, 20]), Some(Event::Battery(20)));
        assert_eq!(event(&[13, 2, 3, 0, 3, 1]), Some(Event::Muted(true)));
        assert_eq!(event(&[13, 2, 3, 0, 10, 2]), Some(Event::Charging(true)));
        assert_eq!(event(&[13, 2, 3, 0, 10, 0]), Some(Event::Charging(false)));
        assert_eq!(event(&[13, 2, 3, 0, 10, 3]), None);
        assert_eq!(event(&[13, 2, 3, 0, 12, 0]), Some(Event::Link(false)));
        assert_eq!(event(&[13, 2, 3, 0, 3, 255]), None);
        assert_eq!(event(&[13, 2, 3, 0, 1, 101]), None);
        assert_eq!(event(&[12, 2, 3, 1, 0, 6, 20]), None);
        assert_eq!(event(&[13, 2, 3, 0, 1]), None);
    }
}
