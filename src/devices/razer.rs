use super::{Collection, Profile, Usb};
use crate::{core::battery::BatteryProfile, protocols::razer};

pub const PROFILES: &[Profile] = &[
    Profile::monitor(
        "razer.blackshark-v3-pro",
        "Razer",
        "BlackShark V3 Pro",
        Usb::new(
            0x1532,
            &[0x0577, 0x0a55],
            Collection::Interface {
                number: 5,
                output: 64,
            },
        ),
        BatteryProfile {
            charge_minutes: Some(240),
            ..BatteryProfile::hours(70)
        },
        razer::blackshark_v3,
    )
    .with_minimum_interval(300),
    Profile::monitor(
        "razer.blackshark-v3",
        "Razer",
        "BlackShark V3",
        Usb::new(
            0x1532,
            &[0x057a],
            Collection::Interface {
                number: 5,
                output: 64,
            },
        ),
        BatteryProfile {
            charge_minutes: Some(240),
            ..BatteryProfile::hours(70)
        },
        razer::blackshark_v3,
    )
    .with_minimum_interval(300),
];
