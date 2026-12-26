use crate::devices::{Collection, Profile, Usb};
use crate::{core::battery::BatteryProfile, protocols::airoha};

pub const PROFILE: Profile = Profile::monitor(
    "audeze.maxwell",
    "Audeze",
    "Maxwell",
    Usb::new(0x3329, &[0x4b19, 0x4b18], Collection::Usage(0xff13, 1)),
    BatteryProfile::hours(80),
    airoha::maxwell,
)
.with_input_report();
