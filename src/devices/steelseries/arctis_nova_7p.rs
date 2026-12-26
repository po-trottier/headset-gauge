use crate::devices::{Collection, Profile, Usb};
use crate::{core::battery::BatteryProfile, protocols::steelseries};

pub const COARSE: Profile = Profile::monitor(
    "steelseries.nova7p",
    "SteelSeries",
    "Arctis Nova 7P",
    Usb::new(0x1038, &[0x220a], Collection::Usage(0xffc0, 1)),
    BatteryProfile {
        reporting_step: 25,
        ..BatteryProfile::hours(38)
    },
    steelseries::nova7_steps,
);

pub const PERCENTAGE: Profile = Profile::monitor(
    "steelseries.nova7p-fw",
    "SteelSeries",
    "Arctis Nova 7P",
    Usb::new(0x1038, &[0x22a7], Collection::Usage(0xffc0, 1)),
    BatteryProfile::hours(38),
    steelseries::nova7,
);
