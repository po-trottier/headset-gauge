# HyperX Tray

See the **HyperX Cloud III S Wireless** battery level and microphone mute state in one Windows 11 tray icon. Hover or right-click for the percentage, estimated time left and Windows mute state.

Requires the 2.4 GHz USB receiver. Runs as a single executable with no service, audio capture, network access or scheduled battery polling.

<img src="docs/screenshots/tray-icons.png?v=92633607" width="737" alt="Tray icons for unmuted, muted with a red crossed-out microphone, charging, low battery and disconnected states">

## Quick start

<img align="right" src="docs/screenshots/battery-status.png" width="300" alt="Tray menu showing 98% charge, About 118 hours left and both microphones muted">

1. [Download hyperx-tray.exe for Windows 11 x64](https://github.com/po-trottier/hyperx-tray/releases/latest/download/hyperx-tray.exe) and save it in a stable folder such as `%LOCALAPPDATA%\Programs\hyperx-tray`.
2. Connect the USB receiver, select adapter mode on the headset and run the executable. It runs in the tray with no main window. Running it again leaves the original instance active.
3. Drag the battery icon from **^** to the taskbar if Windows hides it. You can also use **Settings → Personalization → Taskbar → Other system tray icons**.
4. Right-click the battery icon and enable **Settings → Start with Windows** to launch it at each sign-in. The registration points to the current executable. Toggle it off before moving the file, then enable it from the new location.

**Mute synchronization is on by default.** If the headset or a linked Windows input is muted when the app starts or reconnects, the app keeps them muted. Once synchronized, unmuting either side can open all linked inputs. Turn off **Settings → Sync microphone mute** to use the app as a read-only monitor.

## Using the tray

![Tray menu showing About 118 hours left, mute status and the notification thresholds](docs/screenshots/notification-settings.png)

| Indicator | Behavior |
| --- | --- |
| Battery | The vertical [Segoe Fluent battery](https://learn.microsoft.com/en-us/windows/apps/design/iconography/segoe-fluent-icons-font) shows charge in 10% steps and stays centered when you mute. Hover for the exact percentage. The battery turns red at **20% or below** while discharging. A bolt indicates charging. |
| Red crossed-out microphone | The headset microphone is muted. The symbol follows the headset even when Windows mute sync is off. It stays hidden if the mute state is unavailable. |
| Low battery | In **Settings → Notify at or below**, choose Off, 10%, 20%, 30%, 40% or 50%. The default is 20%. One Windows notification fires at or below that level while discharging. Charging or rising above the selected level rearms the alert. Windows notification settings and Do Not Disturb can suppress the banner. |
| Time left | A separate row below the percentage estimates powered-on time while discharging. The estimate updates when the battery percentage changes. |
| Microphone | The last status row shows headset and Windows mute states. **Windows mixed** means the linked inputs disagree. The [Windows mic indicator](https://support.microsoft.com/en-us/windows/privacy/windows-camera-microphone-and-privacy) can stay visible while muted if NGENUITY has the raw mic open. [Teams calls](https://support.microsoft.com/en-us/teams/meetings/mute-and-unmute-your-mic-in-microsoft-teams) can show a separate call mute control there. |
| Disconnected | The app stays running and waits for the headset to reconnect. |

**Refresh** reads the current status and finds the Windows inputs again. Turning off notifications leaves the red icon warning at 20%. **Exit** stops the current instance and leaves microphone states as they are.

### Startup and recovery

**Start with Windows** runs the app when you sign in. Task Manager shows two processes from the same executable. One manages the tray and headset. The other waits for that process to finish without polling. If the tray process fails, the monitor restarts it after two seconds. Repeated failures increase the delay up to one minute. Both processes stop when you choose **Exit**, close the app normally or sign out.

If the icon disappears, open `%LOCALAPPDATA%\hyperx-tray\hyperx-tray.log` or run this in PowerShell

```powershell
Get-Content "$env:LOCALAPPDATA\hyperx-tray\hyperx-tray.log" -Tail 20
```

The log records local time, process IDs, startup, tray registration failures, shutdown requests, panics and unexpected exit codes. It keeps one previous file, `hyperx-tray.log.old`, rotating at 64 KiB. If both processes stop abruptly, the next launch flags the interruption. An exit code alone may not identify what stopped the process. Check **Event Viewer → Windows Logs → Application** around the same time for a crash report.

### How time left is estimated

The initial estimate uses [HyperX’s rating of up to 120 hours on 2.4 GHz](https://hyperx.com/products/hyperx-cloud-iii-s-wireless-gaming-headset) at 50% volume with continuous playback. Volume, usage and battery age affect actual runtime.

After two consecutive one-point drops, the app uses the elapsed time between them to adjust the estimate. Each valid sample contributes 25% to the moving average. Charging, disconnects and PC sleep interrupt the measurement. The app ignores intervals shorter than 5 minutes or longer than 3 hours. It saves only the average seconds per percentage point in the `SecondsPerPercent` value under `HKCU\Software\HyperX Tray`.

## Compatibility and troubleshooting

- Windows 11 x64. USB IDs `03F0:02CC` and `03F0:06BE` on HID usage `01C0:0001`. Tested with the 02CC receiver. One headset at a time. Bluetooth-only operation and other Cloud models are outside the current scope.
- NGENUITY is optional. Mute sync targets the active capture endpoints named `Microphone (HyperX Cloud III S Wireless)` and `NGENUITY - Microphone (HyperX Virtual Audio Device)`. A renamed or localized input may not match. The app never switches your default devices. Discord, Teams and other in-app mute controls can be independent.
- With the 02CC receiver and NGENUITY 3.3.1 running alone, pressing the headset button to unmute left both Windows inputs muted. Keep sync on if you want both inputs to follow the button. Playback devices, including NGENUITY Spatial, Chat and Microphone Mix, are left alone.
- The receiver uses a [community-documented protocol](https://github.com/Tomlacko/cloud3s-web-control/blob/main/docs/PROTOCOL.md). The app takes a snapshot at startup, on reconnect, after resume and on manual refresh. It listens for battery, charging, link and mute reports without scheduled battery polling. Failed initialization gets bounded retries. If firmware misses an event, use **Refresh**.
- If mute states disagree, check the physical mute LED and the Windows input before speaking. If a hardware mute command cannot be confirmed, the app attempts to keep the linked Windows inputs muted.

## Build from source

Use current stable Rust with Cargo. The Windows GNU build was tested with Rust 1.101.0. Use either the MSVC toolchain with Visual Studio C++ Build Tools and the Windows SDK, or the GNU toolchain with MinGW-w64 `dlltool.exe` and `as.exe` on PATH. [Rustup](https://rustup.rs/) installs Rust. [w64devkit](https://github.com/skeeto/w64devkit/releases) provides the GNU utilities.

From the repository root in PowerShell, with the toolchain installed, run

```powershell
cargo build --release --locked
$dir = Join-Path $env:LOCALAPPDATA 'Programs\hyperx-tray'
New-Item -ItemType Directory -Path $dir -Force | Out-Null
Copy-Item -LiteralPath .\target\release\hyperx-tray.exe -Destination $dir
Start-Process -FilePath (Join-Path $dir 'hyperx-tray.exe') -WindowStyle Hidden
```

For updates, exit the running instance before copying the new build. Cargo resolves `hidapi` with its native Windows backend and Microsoft's `windows` and `windows-core` bindings from `Cargo.lock`. Only the release EXE is required to run the app.

### Checks

```powershell
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
# Optional read-only checks with the headset connected and powered on
cargo test --locked -- --ignored --nocapture
```

For a manual smoke test, leave any calls first. Confirm the physical button changes the tooltip and both Windows inputs. Then change the mute setting in Windows and check the physical LED. Power-cycle the headset while muted and confirm reconnection preserves mute.

### Publishing a release

Update the version in `Cargo.toml` and run `cargo check` to refresh `Cargo.lock`. Write a short summary of user-visible changes and upgrade instructions in `docs/releases/vX.Y.Z.md` using the new version number. See [v1.1.1](docs/releases/v1.1.1.md) for an example. Commit the changes, push `main` first, then push the matching `vX.Y.Z` tag. The [release workflow](.github/workflows/release.yml) checks the version and notes, runs the tests and publishes the notes and Windows x64 executable together on [GitHub Releases](https://github.com/po-trottier/hyperx-tray/releases).

## Adding a headset

Headset profiles are Rust modules compiled into the executable. The [Cloud III S](src/devices/cloud_iii_s.rs) is the only shipping profile. The [example profile](src/devices/example.rs) uses fictional IDs and runs only in tests.

1. Copy the example to `src/devices/my_headset.rs`. Replace the sample IDs, HID usage page and usage with the receiver's actual values. List multiple product IDs together only if they share a protocol.
2. Define how to read the reports. `Field::Byte(&[0x07], 2)` reads the third byte of reports starting with `0x07`. Offsets start at zero and include the report ID. Battery values are percentages. Link, charging and mute use 0 or 1. Use `Field::Custom` to decode a bit field or scale a value. Return `None` for unrelated or invalid reports.
3. Give the model a unique `SecondsPerPercent.<model>` key for its learned battery life. Set `rated_hours` to `None` to wait for measured data. List only the exact Windows capture endpoint names belonging to the headset. Leave the list empty for battery-only devices.
4. Add `mod my_headset;` and `my_headset::PROFILE` to [the registry](src/devices/mod.rs). Update the example tests with real report bytes, run `cargo test --locked` and rebuild. The first accessible match in registry order stays active until its receiver is removed.

Start with `Protocol::INPUT_ONLY` for devices that send reports on their own. An optional `snapshot` function can query the initial status. Only provide `MuteControl` when the device supports reading and writing mute and you can verify the result. A profile can reuse a compatible protocol and replace individual fields with Rust's struct update syntax. See the [variant test](src/devices/example.rs) for an example.

### Platform boundary

`src/devices/` describes models and decodes device reports. `src/headset.rs` handles HID discovery and transport. `src/state.rs` implements estimates, alerts and mute rules. These modules call no Windows APIs directly. `src/windows/` owns the event loop, tray, Core Audio, settings and startup. A Linux port would supply a Linux backend for `hidapi` and replace the Windows module.

## Removal

Disable **Settings → Start with Windows**, choose **Exit**, then delete the executable. The sign-in entry is `HyperX Tray` under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`. Removing `HKCU\Software\HyperX Tray` resets the preferences. You can also delete the logs in `%LOCALAPPDATA%\hyperx-tray`.
