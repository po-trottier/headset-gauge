use crate::devices::{Collection, Profile, Usb};
use crate::{core::battery::BatteryProfile, protocols::steelseries};

pub const COARSE: Profile = Profile::monitor(
    "steelseries.nova7x",
    "SteelSeries",
    "Arctis Nova 7X",
    Usb::new(0x1038, &[0x2206, 0x22a4], Collection::Usage(0xffc0, 1)),
    BatteryProfile {
        reporting_step: 25,
        ..BatteryProfile::hours(38)
    },
    steelseries::nova7_steps,
);

pub const PERCENTAGE: Profile = Profile::monitor(
    "steelseries.nova7x-fw",
    "SteelSeries",
    "Arctis Nova 7X",
    Usb::new(0x1038, &[0x22a5], Collection::Usage(0xffc0, 1)),
    BatteryProfile::hours(38),
    steelseries::nova7,
);
