use super::{Collection, Profile, Usb};
use crate::{core::battery::BatteryProfile, protocols::sony};

pub const PROFILES: &[Profile] = &[
    Profile::monitor(
        "sony.inzone-h5",
        "Sony",
        "INZONE H5",
        Usb::new(0x054c, &[0x0ebf], Collection::Usage(0xff04, 2)),
        BatteryProfile::hours(28),
        sony::inzone,
    ),
    Profile::monitor(
        "sony.inzone-h9-ii",
        "Sony",
        "INZONE H9 II",
        Usb::new(0x054c, &[0x0fa8], Collection::Usage(0xff04, 1)),
        BatteryProfile::hours(30),
        sony::inzone,
    ),
];
