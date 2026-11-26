# VIA Rust prototype

This branch keeps VIA's React interface and replaces Electron with Tauri 2, macOS WebKit, and a Rust `hidapi` transport. The Alice75 definition remains bundled.

## Build

Install Rust and the Xcode command-line tools, then:

```sh
npm ci --ignore-scripts
npm run build:frontend
npm run tauri:build
```

The frontend build prepares upstream VIA; the Tauri preparation script bundles the fonts and native bridge. Electron remains in the repository for the separate VIA Local build, but is not needed to build or run VIA Rust.

Output: `src-tauri/target/release/bundle/macos/VIA Rust.app`.

Read-only hardware diagnostic:

```sh
npm run tauri:probe
```

The probe reads VIA protocol version, layer count, and the first 28 keymap bytes. It does not change mappings or firmware. Quit other keyboard configurators before running it.

## Implementation

- `src-tauri/src/transport.rs`: enumerates only QMK/VIA raw-HID interfaces (`ff60:0061`), opens by interface path, and serializes command/reply exchanges. Uses report ID 0 and 32-byte VIA payloads, with bounded response timeouts.
- `scripts/tauri-bridge.js`: implements the WebHID subset used by VIA, preserving the upstream transport and protocol code. Periodic discovery handles attach/detach. File exports use a native Save dialog through Rust.
- `scripts/prepare-tauri.mjs`: copies the built frontend, installs the bridge, and bundles fonts for WebKit.

## Validation

Seven JavaScript tests and one Rust transport test pass. The read-only probe returned protocol 12, four layers, and the expected first-row keycodes. The native window was visually checked after fixing upstream font loading and redraw dependencies; the fixes are recorded in `scripts/webkit-fonts.patch`. No mappings or firmware were changed during verification.

## Prototype limits

- Hardware verified: Feker Alice75 over USB, protocol 12, four layers. Rust read the keymap; the WebKit interface automatically detected Alice75 and displayed the live keymap, all key legends, and four layer controls. Other keyboards are not yet validated.
- QMK's separate HID console interface is not implemented. External website navigation is disabled in the privileged app window.
- Unsolicited synchronization reports are delivered while an exchange is active; idle notifications are not continuously read.
- Native exports support VIA's normal Blob writes, not the complete File System Access API.
- Local builds are not Apple notarized and have no automatic updater.
- No claim of lower runtime memory or faster interaction without a controlled benchmark including WebKit helper processes.

Keep VIA Local available while evaluating this prototype.
