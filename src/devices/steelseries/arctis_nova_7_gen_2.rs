use crate::devices::{Collection, Profile, Usb};
use crate::{core::battery::BatteryProfile, protocols::steelseries};

pub const PROFILE: Profile = Profile::monitor(
    "steelseries.nova7-gen2",
    "SteelSeries",
    "Arctis Nova 7 Gen 2",
    Usb::new(0x1038, &[0x227e], Collection::Usage(0xffc0, 1)),
    BatteryProfile::hours(50),
    steelseries::nova7,
);
