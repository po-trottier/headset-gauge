use crate::devices::{Collection, Profile, Usb};
use crate::{core::battery::BatteryProfile, protocols::steelseries};

pub const PROFILE: Profile = Profile::monitor(
    "steelseries.nova5",
    "SteelSeries",
    "Arctis Nova 5",
    Usb::new(0x1038, &[0x2232, 0x2253], Collection::Usage(0xffc0, 1)),
    BatteryProfile::hours(50),
    steelseries::nova5,
);
