use crate::devices::{Collection, Profile, Usb};
use crate::{core::battery::BatteryProfile, protocols::sony};

pub const PROFILE: Profile = Profile::monitor(
    "sony.inzone-h5",
    "Sony",
    "INZONE H5",
    Usb::new(0x054c, &[0x0ebf], Collection::Usage(0xff04, 2)),
    BatteryProfile::hours(28),
    sony::inzone,
);
