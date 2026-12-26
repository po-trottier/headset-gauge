// Fictional input-only headset. Compiled for tests, never registered for discovery.
use crate::core::battery::BatteryProfile;
use crate::devices::{Collection, Field, Profile, Protocol, Usb};

pub const PROFILE: Profile = Profile {
    brand: "Example",
    model: "Stereo",
    id: "example.stereo",
    legacy_rate: None,
    usb: Usb::new(0xffff, &[1, 2], Collection::Usage(0xff00, 1)),
    windows_inputs: &[],
    battery: BatteryProfile::DEFAULT,
    protocol: Protocol {
        report_len: 4,
        link: Some(Field::Byte(&[0x07], 1)),
        battery: Some(Field::Byte(&[0x07], 2)),
        charging: Some(Field::Byte(&[0x07], 3)),
        ..Protocol::INPUT_ONLY
    },
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{Event, Status};

    #[test]
    fn matches_only_the_declared_hid_collection() {
        assert!(PROFILE.usb.matches(0xffff, 1, 0xff00, 1, 0, || None));
        assert!(PROFILE.usb.matches(0xffff, 2, 0xff00, 1, 0, || None));
        assert!(!PROFILE.usb.matches(0xffff, 3, 0xff00, 1, 0, || None));
        assert!(!PROFILE.usb.matches(0xfffe, 1, 0xff00, 1, 0, || None));
        assert!(!PROFILE.usb.matches(0xffff, 1, 0xff01, 1, 0, || None));
        assert!(!PROFILE.usb.matches(0xffff, 1, 0xff00, 2, 0, || None));
    }

    #[test]
    fn one_report_can_update_several_fields_without_control_queries() {
        let events = |bytes: &[u8]| PROFILE.protocol.events(bytes).collect::<Vec<_>>();
        assert_eq!(
            events(&[7, 1, 44, 0]),
            [
                Event::Link(true),
                Event::Charging(false),
                Event::Battery(44)
            ]
        );
        assert_eq!(events(&[7, 0, 44, 0]), [Event::Link(false)]);
        assert!(events(&[7]).is_empty());
        assert!(events(&[7, 2, 255, 2]).is_empty());
        assert!(events(&[8, 1, 44, 0]).is_empty());
        assert!(!PROFILE.can_sync());
        assert!(!PROFILE.protocol.incomplete(Status {
            connected: true,
            ..Status::default()
        }));
    }

    #[test]
    fn a_variant_can_override_one_field_and_remain_read_only() {
        let variant = Profile {
            windows_inputs: &["Example input"],
            protocol: Protocol {
                battery: Some(Field::Custom(|report| {
                    let steps = Field::Byte(&[7], 2).read(report)?;
                    steps.checked_mul(10)
                })),
                ..PROFILE.protocol
            },
            ..PROFILE
        };
        assert_eq!(
            variant.protocol.events(&[7, 1, 6, 1]).last(),
            Some(Event::Battery(60))
        );
        assert!(!variant.can_sync());
    }
}
