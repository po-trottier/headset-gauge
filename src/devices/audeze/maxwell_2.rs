use crate::devices::{Collection, Profile, Usb};
use crate::{core::battery::BatteryProfile, protocols::airoha};

pub const PROFILE: Profile = Profile::monitor(
    "audeze.maxwell-2",
    "Audeze",
    "Maxwell 2",
    Usb::new(0x3329, &[0x4b29, 0x4b28], Collection::Usage(0xff13, 1)),
    BatteryProfile::hours(80),
    airoha::maxwell,
)
.with_input_report();
