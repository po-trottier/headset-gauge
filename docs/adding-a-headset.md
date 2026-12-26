# Adding a headset

Each manufacturer has a folder under [src/devices](../src/devices). Put each model in its own Rust file and register it in the manufacturer’s `mod.rs`. Keep firmware revisions for the same model together. Shared commands and decoders belong in [src/protocols](../src/protocols).

For example, [Logitech’s registry](../src/devices/logitech/mod.rs) lists the [ASTRO A50 X](../src/devices/logitech/astro_a50_x.rs) and [ASTRO A50 Gen 5](../src/devices/logitech/astro_a50_gen_5.rs) separately. Both use the same battery query.

```rust
pub const PROFILE: Profile = Profile::monitor(
    "astro.a50-x",
    "Logitech",
    "ASTRO A50 X",
    Usb::new(0x046d, &[0x0b0b], Collection::Usage(0xff32, 0x74)),
    BatteryProfile::hours(24),
    astro::a50,
);
```

1. **Identify the receiver.** Record the VID/PID and the HID collection that carries the battery reports. Confirm usage page and usage, or interface number and report sizes. Match only known combinations. An audio device may expose several unrelated HID paths.
2. **Describe the model.** Give it a stable ID, display name and battery profile. Keep receiver revisions together only when the protocol and gauge agree. Use separate profiles for firmware with a different scale. [Nova 7](../src/devices/steelseries/arctis_nova_7.rs) demonstrates both formats.
3. **Register the model.** In `src/devices/<maker>/mod.rs`, add `mod <model>;` and include `<model>::PROFILE` in `PROFILES`. For a new manufacturer, declare its module and add its slice to [profiles()](../src/devices/mod.rs).
4. **Choose a protocol.** Use an existing reader for a compatible device. For a new command set, implement a function taking `&dyn Io` and returning `Option<Status>` in [src/protocols](../src/protocols). Keep packet construction, validation and timing there. Return `None` on failed exchanges or `Some(Status::default())` for a confirmed offline reply. Leave unknown fields empty. Validate lengths, message types, transaction IDs, ranges and checksums where applicable.
5. **Test and document.** Add a representative request and reply to [the scripted fixtures](../src/protocols/fixtures.rs), using the existing case for an identical protocol. Cover offline, truncated, unrelated and out-of-range replies. Add the receiver and evidence to [compatibility.md](compatibility.md). Run the [checks](../README.md#checks). Mark a device experimental until a real receiver verifies it.

## Battery and notifications

Use the advertised runtime for the actual wireless mode. `BatteryProfile::DEFAULT` waits for measurements. `rated_hours` seeds the initial estimate, `reporting_step` is the size of a complete drop in percentage points and `charge_minutes` records a known full charge time for reference. The app makes no prediction of time to full. Convert raw gauge units to percentages inside the protocol. Only set `charging: Some(false)` on evidence of discharge.

## Events and optional controls

- For unsolicited input reports, start with the [input-only example](../src/devices/example/stereo.rs). Use `Field::Byte(prefix, offset)`, `Field::Bit(prefix, offset, bit)` or `Field::Custom(decode)`. Offsets count from the beginning of the report as returned by hidapi. A nonzero report ID is included. Link, charging and mute values are 0 or 1. Unrelated reports return `None`.
- Set `snapshot` without a polling interval for an initial query followed by events, as in [Cloud III S](../src/protocols/hyperx.rs). Use Rust struct update syntax to override individual fields for a variant.
- `Profile::monitor` runs a status query on a receiver worker every five minutes. Use `.with_minimum_interval(seconds)` for stricter manual refresh limits and `.with_input_report()` if the protocol needs HID GET_INPUT_REPORT. The [Airoha reader](../src/protocols/airoha.rs) handles fragmented reports shared by two brands.
- Keep controls disabled unless the physical button, hardware readback and exact Windows input names have been verified. A `MuteControl` implementation needs both read and write callbacks. Confirm writes by reading back the hardware state. Never fall back to the default Windows microphone.

## Platform boundary

| Location | Responsibility |
| --- | --- |
| [devices](../src/devices) | Model metadata, receiver matching and protocol selection |
| [protocols](../src/protocols) | Device exchanges over a small I/O interface |
| [core](../src/core) | Portable status, battery learning, alerts and mute decisions |
| [transport](../src/transport) | HID discovery, open handles, workers and receiver updates |
| [platform/windows](../src/platform/windows) | HID capability queries, native input reports, Core Audio, settings, lifecycle and tray |

The executable currently targets Windows. A Linux port would need a hidapi backend, equivalents for the Windows HID helpers, and native audio, settings, startup and tray integration. The profile, protocol and core tests can run without physical devices.
