use crate::devices::{Collection, Profile, Usb};
use crate::{core::battery::BatteryProfile, protocols::steelseries};

pub const PROFILE: Profile = Profile::monitor(
    "steelseries.nova3p",
    "SteelSeries",
    "Arctis Nova 3P Wireless",
    Usb::new(0x1038, &[0x2269], Collection::Usage(0xffc0, 1)),
    BatteryProfile::hours(30),
    steelseries::nova5,
);
