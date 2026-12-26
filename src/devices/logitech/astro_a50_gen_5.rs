use crate::devices::{Collection, Profile, Usb};
use crate::{core::battery::BatteryProfile, protocols::astro};

pub const PROFILE: Profile = Profile::monitor(
    "astro.a50-gen5",
    "Logitech",
    "ASTRO A50 Gen 5",
    Usb::new(0x046d, &[0x0b1c], Collection::Usage(0xff32, 0x74)),
    BatteryProfile::hours(24),
    astro::a50,
);
