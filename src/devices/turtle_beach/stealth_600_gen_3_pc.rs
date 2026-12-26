use crate::devices::{Collection, Profile, Usb};
use crate::{core::battery::BatteryProfile, protocols::airoha};

pub const PROFILE: Profile = Profile::monitor(
    "turtle_beach.stealth-600-gen3",
    "Turtle Beach",
    "Stealth 600 Gen 3 PC",
    Usb::new(
        0x10f5,
        &[0x224c],
        Collection::Page {
            page: 0xff13,
            input: 62,
            output: 62,
        },
    ),
    BatteryProfile::hours(80),
    airoha::race,
)
.with_input_report();
