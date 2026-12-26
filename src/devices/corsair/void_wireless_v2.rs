use crate::devices::{Collection, Profile, Usb};
use crate::{core::battery::BatteryProfile, protocols::corsair};

pub const PROFILE: Profile = Profile::monitor(
    "corsair.void-v2",
    "Corsair",
    "VOID Wireless v2",
    Usb::new(
        0x1b1c,
        &[0x2a08],
        Collection::Interface {
            number: 4,
            output: 65,
        },
    ),
    BatteryProfile::hours(70),
    corsair::void_v2,
);
