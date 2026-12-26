use super::{Collection, Profile, Usb};
use crate::{core::battery::BatteryProfile, protocols::steelseries};

pub const PROFILES: &[Profile] = &[
    Profile::monitor(
        "steelseries.nova7",
        "SteelSeries",
        "Arctis Nova 7",
        Usb::new(
            0x1038,
            &[0x2202, 0x223a, 0x227a],
            Collection::Usage(0xffc0, 1),
        ),
        BatteryProfile {
            reporting_step: 25,
            ..BatteryProfile::hours(38)
        },
        steelseries::nova7_steps,
    ),
    Profile::monitor(
        "steelseries.nova7-fw",
        "SteelSeries",
        "Arctis Nova 7",
        Usb::new(0x1038, &[0x22a1, 0x22a9], Collection::Usage(0xffc0, 1)),
        BatteryProfile::hours(38),
        steelseries::nova7,
    ),
    Profile::monitor(
        "steelseries.nova7p",
        "SteelSeries",
        "Arctis Nova 7P",
        Usb::new(0x1038, &[0x220a], Collection::Usage(0xffc0, 1)),
        BatteryProfile {
            reporting_step: 25,
            ..BatteryProfile::hours(38)
        },
        steelseries::nova7_steps,
    ),
    Profile::monitor(
        "steelseries.nova7p-fw",
        "SteelSeries",
        "Arctis Nova 7P",
        Usb::new(0x1038, &[0x22a7], Collection::Usage(0xffc0, 1)),
        BatteryProfile::hours(38),
        steelseries::nova7,
    ),
    Profile::monitor(
        "steelseries.nova7x",
        "SteelSeries",
        "Arctis Nova 7X",
        Usb::new(0x1038, &[0x2206, 0x22a4], Collection::Usage(0xffc0, 1)),
        BatteryProfile {
            reporting_step: 25,
            ..BatteryProfile::hours(38)
        },
        steelseries::nova7_steps,
    ),
    Profile::monitor(
        "steelseries.nova7x-fw",
        "SteelSeries",
        "Arctis Nova 7X",
        Usb::new(0x1038, &[0x22a5], Collection::Usage(0xffc0, 1)),
        BatteryProfile::hours(38),
        steelseries::nova7,
    ),
    Profile::monitor(
        "steelseries.nova7-gen2",
        "SteelSeries",
        "Arctis Nova 7 Gen 2",
        Usb::new(0x1038, &[0x227e], Collection::Usage(0xffc0, 1)),
        BatteryProfile::hours(50),
        steelseries::nova7,
    ),
    Profile::monitor(
        "steelseries.nova5",
        "SteelSeries",
        "Arctis Nova 5",
        Usb::new(0x1038, &[0x2232, 0x2253], Collection::Usage(0xffc0, 1)),
        BatteryProfile::hours(50),
        steelseries::nova5,
    ),
    Profile::monitor(
        "steelseries.nova3",
        "SteelSeries",
        "Arctis Nova 3P/3X Wireless",
        Usb::new(0x1038, &[0x2269, 0x226d], Collection::Usage(0xffc0, 1)),
        BatteryProfile::hours(30),
        steelseries::nova5,
    ),
    Profile::monitor(
        "steelseries.nova-pro-omni",
        "SteelSeries",
        "Arctis Nova Pro Omni",
        Usb::new(0x1038, &[0x2290], Collection::Usage(0xffc0, 1)),
        BatteryProfile::DEFAULT,
        steelseries::omni,
    ),
];
