# Headset Gauge compatibility

This table describes the **multi-headset branch**. Published versions through v1.1.1 support only the Cloud III S Wireless.

**20 models across 8 brands** map to 23 profiles and 34 USB IDs. Variants such as the Nova 7, 7P and 7X have separate entries. The three extra profiles handle firmware differences. The list combines recommendations from [Tom’s Hardware](https://www.tomshardware.com/best-picks/best-wireless-headsets) and [RTINGS](https://www.rtings.com/headphones/reviews/best/wireless-gaming-headsets) with related models that have documented receiver protocols. It is not a sales ranking.

## What has been tested

- **Physical test** on Windows 11 with a HyperX Cloud III S Wireless and USB receiver `03F0:02CC`. The branch read charge, charging state, hardware mute and two Windows input states, calculated runtime and registered a temporary tray icon. The automated check does not change mute or exercise the physical button.
- **Experimental** for every other receiver, including `03F0:06BE`. [Simulated HID exchanges](../src/protocols/fixtures.rs) exercise outgoing commands and decoding for all 23 profiles. Additional tests cover invalid reports, device selection, removal, independent estimates, alerts and microphone ownership. Synthetic data cannot confirm that Windows exposes the expected collection, a particular firmware replies, or another app shares access.
- **Windows only**. Connect the specified USB receiver or base in PC mode. Bluetooth-only connections, direct charging cables, other product IDs and arbitrary console variants are outside this table.

## Receiver matrix

USB IDs are hexadecimal. Hours are starting estimates based on advertised runtime. **Battery** includes a charging query, estimated runtime and low alerts when the receiver confirms discharge. **Level only** omits charging, time left and low alerts. **Sync** includes hardware mute reporting and bidirectional Windows mute synchronization. Only the first row can change mute.

| Model | Vendor and product IDs | Hours | Features and limits |
| --- | --- | ---: | --- |
| [HyperX Cloud III S Wireless](https://hyperx.com/products/hyperx-cloud-iii-s-wireless-gaming-headset) | `03F0:02CC, 06BE` | 120 | Battery + Sync. Event-driven. Only 02CC physically tested. |
| [HyperX Cloud III Wireless](https://hyperx.com/products/hyperx-cloud-iii-wireless-gaming-headset) | `03F0:0FCC, 05B7, 0C9D` | 120 | Battery. Uses a different command set from the III S. |
| [Audeze Maxwell](https://www.audeze.com/pages/maxwell-user-guide) | `3329:4B19, 4B18` | 80 | Level only. Some receivers retain stale readings or stop responding. |
| [Audeze Maxwell 2](https://www.audeze.com/products/maxwell-2-wireless-gaming-headset) | `3329:4B29, 4B28` | 80 | Level only. Same receiver limitations. |
| [Corsair VOID Wireless v2](https://www.corsair.com/us/en/p/gaming-headsets/ca-9011379-ww/void-wireless-v2-gaming-headset-carbon-ca-9011379-ww) | `1B1C:2A08` | 70 | Battery. First pairing slot, interface 4, 65-byte reports. Charging is advisory. Values below 1% are ambiguous. |
| [Logitech ASTRO A50 X](https://www.logitechg.com/en-us/shop/p/a50-x-astro-wireless-headset) | `046D:0B0B` | 24 | Battery via base station. A cached value can outlive the wireless link. |
| [Logitech ASTRO A50 Gen 5](https://www.logitechg.com/en-eu/discover/learn/console-gaming-gift-guide) | `046D:0B1C` | 24 | Battery via base station. Earlier generations use another protocol. |
| [Razer BlackShark V3 Pro](https://www.razer.com/gaming-headsets/razer-blackshark-v3-pro) | `1532:0577, 0A55` | 70 | Battery. Receiver charging flag only. Includes Xbox receiver in PC mode. |
| [Razer BlackShark V3](https://www.razer.com/gaming-headsets/razer-blackshark-v3) | `1532:057A` | 70 | Battery. Same limits. V3 X uses a different protocol. |
| [Sony INZONE H5](https://electronics.sony.com/t/inzone-gaming-gear) | `054C:0EBF` | 28 | Battery. Vendor usage FF04:0002. |
| [Sony INZONE H9 II](https://electronics.sony.com/t/inzone-gaming-gear) | `054C:0FA8` | 30 | Battery. Vendor usage FF04:0001. |
| [SteelSeries Arctis Nova 7](https://steelseries.com/gaming-headsets/arctis-nova-7) | `1038:2202, 223A, 227A, 22A1, 22A9` | 38 | Battery. First three IDs report 25% steps. |
| SteelSeries Arctis Nova 7P | `1038:220A, 22A7` | 38 | Battery. 220A reports 25% steps. |
| SteelSeries Arctis Nova 7X | `1038:2206, 22A4, 22A5` | 38 | Battery. First two IDs report 25% steps. |
| [SteelSeries Arctis Nova 7 Gen 2](https://steelseries.com/gaming-headsets/arctis-nova-7-gen-2/specifications) | `1038:227E` | 50 | Battery. This ID only. |
| [SteelSeries Arctis Nova 5](https://www.tomshardware.com/peripherals/gaming-headsets/steelseries-arctis-nova-5-wireless-review) | `1038:2232, 2253` | 50 | Battery. Uses the 2.4 GHz rating. |
| [SteelSeries Arctis Nova 3P Wireless](https://steelseries.com/press/155-steelseries-unveils-the-arctis-nova-3-wireless-series-headsets-x-arctis) | `1038:2269` | 30 | Battery. Wireless only. |
| [SteelSeries Arctis Nova 3X Wireless](https://steelseries.com/press/155-steelseries-unveils-the-arctis-nova-3-wireless-series-headsets-x-arctis) | `1038:226D` | 30 | Battery. Wireless only. |
| [SteelSeries Arctis Nova Pro Omni](https://steelseries.com/gaming-headsets/arctis-nova-pro-omni) | `1038:2290` | — | Battery. Runtime needs measured data. Hub offline detection is provisional. |
| [Turtle Beach Stealth 600 Gen 3 PC](https://www.turtlebeach.com/products/stealth-600-headset) | `10F5:224C` | 80 | Level only. Requires a 62-byte FF13 receiver. |

The Cloud III S listens for changes. Other profiles request status on connection and every five minutes while the receiver is present. **Refresh** can request a reading after five seconds, except on BlackShark V3 receivers, where even manual refresh waits for the five-minute interval. [Frequent requests have been reported to interrupt audio](https://github.com/ahizechi/Battery/blob/fc95f7d36bf635735ddeef09e75559323b0b32f3/src/drivers/razer_headset.cpp#L1-L10). Avoid running multiple utilities that query these receivers. An unanswered request can show as disconnected until the next read.

On coarse gauges, a 20% alert can arrive at the next reported level below 25%. Consider setting the alert to 30% so the 25% step triggers a warning.

## Guide picks without profiles

The lists overlap. Seven of the ten distinct headline recommendations have a profile for at least one receiver. For **HyperX Cloud Stinger 3 Wireless**, **Turtle Beach Atlas Air** and **Turtle Beach Stealth 500**, I could not verify a matching Windows HID collection and battery exchange together. The app skips them. A useful contribution includes the exact model, firmware, receiver VID/PID, HID usage and report sizes, plus anonymized request and response bytes for known battery states. Remove device serials and Windows paths.

## Protocol references

- [Cloud III S protocol](https://github.com/Tomlacko/cloud3s-web-control/blob/main/docs/PROTOCOL.md) for events, queries and mute confirmation.
- [HeadsetControl device descriptions](https://github.com/Sapd/HeadsetControl/tree/580e62d43a1f6bb9be0c2f90a589fc68a2ae6c25/lib/devices) for SteelSeries revisions, Sony INZONE transactions, Corsair properties and Audeze RACE messages.
- [Battery Windows drivers](https://github.com/ahizechi/Battery/tree/fc95f7d36bf635735ddeef09e75559323b0b32f3/src/drivers) for Windows collection matching, ASTRO, HyperX Cloud III, Razer, SteelSeries and Audeze offline behavior.
- [Stealth 600 Gen 3 PC protocol](https://github.com/Jcbeleno/tb-stealth600/blob/89f84785c1f1b8ed3cb93edc8f04eebe6e84cb3f/tb600.py) for the PC receiver and battery request.

The references are design inputs. The executable runs the Rust implementations in this repository without launching another utility.
