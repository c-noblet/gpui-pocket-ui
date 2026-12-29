# gpui-pocket-ui

Components for [GPUI](https://github.com/zed-industries/zed) apps on a phone, built on
[`gpui-pocket`](https://github.com/c-noblet/gpui-pocket). I build it for my own apps.

A Component is a Draft until it can be used by touch, by keyboard and with a screen reader,
and was proven in the gallery on a real phone. None has been, so every one is a Draft. Expect
missing roles and labels, fixed colours and API changes.

| Component | Module | Label |
|---|---|---|
| Buttons: elevated, filled, tonal, outlined, text, icon | `material` | Draft |
| FAB, extended FAB | `material` | Draft |
| Chip | `material` | Draft |
| Segmented button | `material` | Draft |
| Checkbox, radio | `material` | Draft |
| Switch | `material` | Draft |
| Slider, range slider | `material` | Draft |
| Text field, text input | `material` | Draft |
| Search bar, search view | `material` | Draft |
| Menu | `material` | Draft |
| Top app bar, bottom app bar | `material` | Draft |
| Navigation bar, rail, drawer | `material` | Draft |
| Tab bar | `material` | Draft |
| List tile, expansion tile | `material` | Draft |
| Card, surface, hero card | `material` | Draft |
| Divider, tooltip, badge | `material` | Draft |
| Scaffold | `material` | Draft |
| Dialogs: basic, full screen, simple | `material` | Draft |
| Bottom sheet, snackbar | `material` | Draft |
| Progress indicators: linear, circular | `material` | Draft |
| Panel, buttons, segmented control, settings list, toggle | `glass` | Draft |
| Notification banner, search bar, slider, tab bar, hero card | `glass` | Draft |
| Progress bar, avatar, badge, stat card, skeleton | `shared` | Draft |

## Use

```toml
gpui-pocket-ui = { git = "https://github.com/c-noblet/gpui-pocket-ui", branch = "main" }
```

The crate is not on crates.io. It needs `gpui` 0.3.0.

## Gallery

`gallery/` is an app that shows the Components. With the Android SDK, the NDK and `cargo-ndk`:

```sh
cd gallery
./build.sh android --device
```

iOS is compiled by a CI workflow started by hand, and was not tried on a device.

## Licence

Apache-2.0. See `NOTICE` for where the code comes from.
