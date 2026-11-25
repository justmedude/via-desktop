# VIA Local for Apple Silicon

This branch updates the community VIA Desktop shell to Electron 45.5.0 and bundles the VIA configurator at commit `75a7275fd4e13b20f6d646583c5b6cbac8a9e92d`.

The Feker Alice75 USB definition (VID `36b0`, PID `3016`) is included, so a fresh installation can discover this keyboard without importing a JSON file. Definitions default to local mode; the bundled Alice75 remains available when catalog downloads are enabled. The upstream custom-definition initialization ordering fix is retained. USB permission checks are restricted to the local app origin. Automatic upstream binary updates are disabled for this custom build.

## Build on macOS

```sh
npm ci
node node_modules/electron/install.js
npm run build:frontend
npm run typecheck
npm test
npm run bundle:mac
```

Output: `out/VIA Local.app`. The packaging script uses the installed Electron runtime and applies an ad-hoc code signature. It does not use an Apple Developer identity or notarization. The resulting architecture matches the installed Electron runtime; this build was made on arm64.

The frontend script checks out a pinned VIA revision, updates its Vite tooling, builds keyboard definitions, adds Alice75, and bundles the app. Use a clean `.frontend` checkout for a fresh rebuild.

## Alice75 profile provenance

Source: https://fekertech.com/blogs/qmk-via/feker-alice75-qmk-via
Archive: https://cdn.shopify.com/s/files/1/0841/6359/2476/files/Alice75.zip
File: `Alice75(1).JSON`, copied unchanged into `profiles/Alice75.json`.

No keyboard firmware changes are required. This remains VIA, not Vial.

## Validation

- TypeScript check and existing definition-cache tests.
- Packaged app launched with a fresh settings directory and automatically connected to the USB Alice75 without importing a definition.
- Live keymap, four layers, and lighting settings read successfully.
- Keyboard mappings and firmware were not modified during verification.
