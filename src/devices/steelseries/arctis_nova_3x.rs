use crate::devices::{Collection, Profile, Usb};
use crate::{core::battery::BatteryProfile, protocols::steelseries};

pub const PROFILE: Profile = Profile::monitor(
    "steelseries.nova3x",
    "SteelSeries",
    "Arctis Nova 3X Wireless",
    Usb::new(0x1038, &[0x226d], Collection::Usage(0xffc0, 1)),
    BatteryProfile::hours(30),
    steelseries::nova5,
);
