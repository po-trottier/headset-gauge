use crate::devices::{Collection, Profile, Usb};
use crate::{core::battery::BatteryProfile, protocols::steelseries};

pub const PROFILE: Profile = Profile::monitor(
    "steelseries.nova-pro-omni",
    "SteelSeries",
    "Arctis Nova Pro Omni",
    Usb::new(0x1038, &[0x2290], Collection::Usage(0xffc0, 1)),
    BatteryProfile::DEFAULT,
    steelseries::omni,
);
