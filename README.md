# Headset Gauge

Monitor wireless headset batteries from the Windows 11 system tray. Hover over the icon to see the charge and estimated time left. Get low-battery alerts and sync microphone mute on supported headsets.

**[Check your receiver and available features](docs/compatibility.md)** · 20 models across 8 brands. The Cloud III S has been tested on hardware. Other models are experimental and have simulated protocol tests.

[Version 2.0.0](docs/releases/v2.0.0.md) adds multi-headset support. **[Releases through v1.1.1](https://github.com/po-trottier/headset-gauge/releases) support the Cloud III S only.** [Build this branch](#build-from-source) to try the other profiles.

One native Rust executable. No service, audio recording or network access. Requires a supported USB receiver or base station.

<img src="docs/screenshots/tray-icons.png?v=92633607" width="737" alt="Tray icons for unmuted, muted with a red crossed-out microphone, charging, low battery and disconnected states">

## Quick start

<img align="right" src="docs/screenshots/battery-status.png" width="300" alt="Tray menu showing 98% charge, About 118 hours left and both microphones muted">

1. [Build this branch](#build-from-source) or [download the stable Cloud III S version for Windows 11 x64](https://github.com/po-trottier/headset-gauge/releases/latest/download/headset-gauge.exe). Keep `headset-gauge.exe` in a stable folder such as `%LOCALAPPDATA%\Programs\headset-gauge`.
2. Connect the USB receiver, select adapter mode on the headset and run the executable. It runs in the tray with no main window. Running it again leaves the original instance active.
3. Drag the battery icon from **^** to the taskbar if Windows hides it. You can also use **Settings → Personalization → Taskbar → Other system tray icons**.
4. Right-click the battery icon and enable **Settings → Start with Windows** to launch it at each sign-in. The registration points to the current executable. Toggle it off before moving the file, then enable it from the new location.

**Upgrading from HyperX Tray** — Disable **Start with Windows** before moving or renaming the executable, choose **Exit**, then enable it from the new location. Headset Gauge reads your previous preferences. The two versions share a single-instance lock.

**Mute synchronization is on by default where supported.** If the headset or a linked Windows input is muted when the app starts or reconnects, the app keeps them muted. Once synchronized, unmuting either side can open all linked inputs. Turn off **Settings → Sync microphone mute** to use the app as a read-only monitor.

## Using the tray

When several receivers are present, **Headsets** selects the primary icon. The app initially prefers a connected headset. Enable **Settings → One icon per headset** to see all of them. Individual headsets keep separate estimates and low-battery alerts even with one icon. The notification threshold and mute sync setting apply across devices.

The screenshots show the Cloud III S. Battery-only profiles omit the microphone row and mute setting.

![Tray menu showing About 118 hours left, mute status and the notification thresholds](docs/screenshots/notification-settings.png)

| Indicator | Behavior |
| --- | --- |
| Battery | The vertical [Segoe Fluent battery](https://learn.microsoft.com/en-us/windows/apps/design/iconography/segoe-fluent-icons-font) shows charge in 10% steps and stays centered when you mute. Hover for the reported percentage. Coarse gauges show “About”. The battery turns red at **20% or below** while discharging. A bolt indicates charging. |
| Red crossed-out microphone | The headset microphone is muted. The symbol follows the headset even when Windows mute sync is off. It stays hidden if the mute state is unavailable. |
| Low battery | In **Settings → Notify at or below**, choose Off, 10%, 20%, 30%, 40% or 50%. The default is 20%. One Windows notification fires at or below that level while discharging. Charging or rising above the selected level rearms the alert. Windows notification settings and Do Not Disturb can suppress the banner. |
| Time left | A separate row below the percentage estimates powered-on time while discharging. The estimate updates when the battery percentage changes. |
| Microphone | The last status row shows headset and Windows mute states. **Windows mixed** means the linked inputs disagree. The [Windows mic indicator](https://support.microsoft.com/en-us/windows/privacy/windows-camera-microphone-and-privacy) can stay visible while muted if NGENUITY has the raw mic open. [Teams calls](https://support.microsoft.com/en-us/teams/meetings/mute-and-unmute-your-mic-in-microsoft-teams) can show a separate call mute control there. |
| Disconnected | The app stays running and waits for the headset to reconnect. |

**Refresh** checks for new receivers and Windows inputs. The Cloud III S sends status changes automatically. Other models use background queries every five minutes. Manual refresh respects each receiver’s [minimum interval](docs/compatibility.md). Turning off notifications leaves the red icon warning at 20%. **Exit** stops the current instance and leaves microphone states as they are.

### Startup and recovery

**Start with Windows** runs the app when you sign in. Task Manager shows two processes from the same executable. One manages the tray and headset. The other waits for that process to finish without polling. If the tray process fails, the monitor restarts it after two seconds. Repeated failures increase the delay up to one minute. Both processes stop when you choose **Exit**, close the app normally or sign out.

If the icon disappears, open `%LOCALAPPDATA%\headset-gauge\headset-gauge.log` or run this in PowerShell

```powershell
Get-Content "$env:LOCALAPPDATA\headset-gauge\headset-gauge.log" -Tail 20
```

The log records local time, process IDs, startup, tray registration failures, shutdown requests, panics and unexpected exit codes. It keeps one previous file, `headset-gauge.log.old`, rotating at 64 KiB. If both processes stop abruptly, the next launch flags the interruption. An exit code alone may not identify what stopped the process. Check **Event Viewer → Windows Logs → Application** around the same time for a crash report.

### How time left is estimated

Each profile supplies its advertised battery life when available. For example, a Cloud III S at 98% starts at about 118 hours based on [HyperX’s 120-hour rating over 2.4 GHz](https://hyperx.com/products/hyperx-cloud-iii-s-wireless-gaming-headset). Volume, radio mode, effects and battery age affect actual runtime. A profile with no rating waits for measured data. Receivers that cannot report charging omit estimates and low-battery alerts.

After two consecutive one-step drops, the app divides the elapsed time by the step size. Each valid sample contributes 25% to the moving average. Charging, disconnects, skipped steps and PC sleep interrupt measurement. Samples outside 5 minutes to 3 hours per percentage point are ignored. Each receiver saves its own average under `HKCU\Software\Headset Gauge`, keyed by profile and a hash of the HID path. A different USB port or firmware can change the key.

## Compatibility and troubleshooting

See the [receiver matrix](docs/compatibility.md) for Windows 11 x64 support, USB IDs, protocol sources and limitations. Bluetooth-only operation is unsupported. The app skips unknown receivers and avoids mute writes when two receivers might share an input or Windows lists duplicate matching names.

### Cloud III S Wireless

- NGENUITY is optional. Mute sync targets the active capture endpoints named `Microphone (HyperX Cloud III S Wireless)` and `NGENUITY - Microphone (HyperX Virtual Audio Device)`. A renamed or localized input may not match. The app never switches your default devices. Discord, Teams and other in-app mute controls can be independent.
- With the 02CC receiver and NGENUITY 3.3.1 running alone, pressing the headset button to unmute left both Windows inputs muted. Keep sync on if you want both inputs to follow the button. Playback devices, including NGENUITY Spatial, Chat and Microphone Mix, are left alone.
- The Cloud III S receiver uses a [community-documented protocol](https://github.com/Tomlacko/cloud3s-web-control/blob/main/docs/PROTOCOL.md). The app takes a snapshot at startup, on reconnect, after resume and on manual refresh. It listens for battery, charging, link and mute reports without scheduled battery polling. Failed initialization gets bounded retries. If firmware misses an event, use **Refresh**.
- If mute states disagree, check the physical mute LED and the Windows input before speaking. If a hardware mute command cannot be confirmed, the app attempts to keep the linked Windows inputs muted.

## Build from source

Use current stable Rust with Cargo. The Windows GNU build was tested with Rust 1.101.0. Use either the MSVC toolchain with Visual Studio C++ Build Tools and the Windows SDK, or the GNU toolchain with MinGW-w64 `dlltool.exe` and `as.exe` on PATH. [Rustup](https://rustup.rs/) installs Rust. [w64devkit](https://github.com/skeeto/w64devkit/releases) provides the GNU utilities.

From the repository root in PowerShell, with the toolchain installed, run

```powershell
cargo build --release --locked
$dir = Join-Path $env:LOCALAPPDATA 'Programs\headset-gauge'
New-Item -ItemType Directory -Path $dir -Force | Out-Null
Copy-Item -LiteralPath .\target\release\headset-gauge.exe -Destination $dir
Start-Process -FilePath (Join-Path $dir 'headset-gauge.exe') -WindowStyle Hidden
```

For updates, exit the running instance before copying the new build. Cargo resolves `hidapi` with its native Windows backend and Microsoft's `windows` and `windows-core` bindings from `Cargo.lock`. Only the release EXE is required to run the app.

### Checks

```powershell
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
# Optional read-only Cloud III S check with Windows Explorer running
cargo test --locked -- --ignored --nocapture
```

The ignored test reads the physical headset and active Windows inputs and briefly registers a temporary tray icon. It does not change mute or settings. For a manual smoke test, leave any calls first. Confirm the physical button changes the tooltip and both Windows inputs. Then change the mute setting in Windows and check the physical LED. Power-cycle the headset while muted and confirm reconnection preserves mute.

### Publishing a release

Update the version in `Cargo.toml` and run `cargo check` to refresh `Cargo.lock`. Write a short summary of user-visible changes and upgrade instructions in `docs/releases/vX.Y.Z.md` using the new version number. See [v1.1.1](docs/releases/v1.1.1.md) for an example. Commit the changes, push `main` first, then push the matching `vX.Y.Z` tag. The [release workflow](.github/workflows/release.yml) checks the version and notes, runs the tests and publishes the notes and Windows x64 executable together on [GitHub Releases](https://github.com/po-trottier/headset-gauge/releases).

## Adding a headset

Each [manufacturer](src/devices) has a folder with one Rust file per model. Its `mod.rs` registers those profiles. A new model that speaks an existing protocol needs a profile entry and a test. [Follow the contributor guide](docs/adding-a-headset.md) for USB matching, battery ratings, report fields, custom queries and verification.

## Removal

Disable **Settings → Start with Windows**, choose **Exit**, then delete the executable. The sign-in entry is `Headset Gauge` under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`. Preferences are stored in `HKCU\Software\Headset Gauge`. If you upgraded, the app also reads previous values in `HKCU\Software\HyperX Tray` as fallbacks. You can also delete the logs in `%LOCALAPPDATA%\headset-gauge`.
