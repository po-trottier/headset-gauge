use crate::devices::{Collection, Profile, Usb};
use crate::{core::battery::BatteryProfile, protocols::steelseries};

pub const COARSE: Profile = Profile::monitor(
    "steelseries.nova7",
    "SteelSeries",
    "Arctis Nova 7",
    Usb::new(
        0x1038,
        &[0x2202, 0x223a, 0x227a],
        Collection::Usage(0xffc0, 1),
    ),
    BatteryProfile {
        reporting_step: 25,
        ..BatteryProfile::hours(38)
    },
    steelseries::nova7_steps,
);

pub const PERCENTAGE: Profile = Profile::monitor(
    "steelseries.nova7-fw",
    "SteelSeries",
    "Arctis Nova 7",
    Usb::new(0x1038, &[0x22a1, 0x22a9], Collection::Usage(0xffc0, 1)),
    BatteryProfile::hours(38),
    steelseries::nova7,
);
