mod cloud_iii_s;
use super::{Collection, Profile, Usb};
use crate::{core::battery::BatteryProfile, protocols::hyperx};

pub const PROFILES: &[Profile] = &[
    cloud_iii_s::PROFILE,
    Profile::monitor(
        "hyperx.cloud-iii",
        "HyperX",
        "Cloud III Wireless",
        Usb::new(
            0x03f0,
            &[0x0fcc, 0x05b7, 0x0c9d],
            Collection::Reports {
                input: 62,
                output: 62,
            },
        ),
        BatteryProfile {
            charge_minutes: Some(270),
            ..BatteryProfile::hours(120)
        },
        hyperx::cloud_iii,
    ),
];
