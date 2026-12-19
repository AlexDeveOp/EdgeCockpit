# EdgeCockpit

**English** | [Español](README.es.md)

[![CI](https://github.com/AlexDeveOp/EdgeCockpit/actions/workflows/ci.yml/badge.svg)](https://github.com/AlexDeveOp/EdgeCockpit/actions/workflows/ci.yml)
[![OpenSSF Scorecard](https://api.scorecard.dev/projects/github.com/AlexDeveOp/EdgeCockpit/badge)](https://scorecard.dev/viewer/?uri=github.com/AlexDeveOp/EdgeCockpit)

An Elgato Stream Deck plugin for Star Citizen that fills the **Corsair Xeneon Edge**. It is a fork of
[StarDeck](https://github.com/cig-oss/sc-stardeck-plugin) by Cloud Imperium Games.

> This project is unofficial and independent. It is neither endorsed nor supported by Roberts Space
> Industries or Cloud Imperium Games.

## Why

The Stream Deck widget of Corsair iCUE is a virtual deck that identifies itself as a *Stream Deck
Mobile*. StarDeck therefore gives it the 5x3 phone profile, although the widget has 8x4 keys at
sizes L and XL. EdgeCockpit gives that device the full 8x4 layout: all nine pages (Flight, Ship, Ship
Weapons, Ship IFCS, On Foot, Social, Mining, Salvage and Scanning), the emote folders and automatic
page switching.

It also adds a **panel**: a virtual Stream Deck + XL with 36 keys and six dials with their touch strip,
which the Stream Deck widget of iCUE can't show. It has its own iCUE widget and an editor.

It installs next to the official plugin and doesn't replace it.

## Status

Early development: 0.1.0 is the first version. Download it from
[Releases](https://github.com/AlexDeveOp/EdgeCockpit/releases).

- [x] 8x4 profile for the Xeneon Edge
- [x] Panel with 36 keys and six dials, with its own iCUE widget and editor
- [x] Panel, editor and widget in English and Spanish
- [ ] Key labels and action settings in Spanish

## Install

Follow the **[installation and setup guide](docs/INSTALL.md)**: telemetry, plugin, widget, editor and what to do
if something fails.

## Requirements

- Windows 10 or later.
- The Stream Deck app 7.1 or later. You don't need a Stream Deck.
- Corsair iCUE with its Stream Deck widget at size L or XL, for the Xeneon Edge.
- Star Citizen with telemetry on: **Options > Comms, FOIP, VR & Head Tracking**, or these lines in
  the `user.cfg` file of your game folder:

  ```
  server.game.telemetry.enabled = 1
  server.game.telemetry.trigger.actions.enabled = 1
  ```

The plugin reads the telemetry passphrase from your game profile. You can also enter it under
**Global Plugin Settings** on any EdgeCockpit key.

## The panel

The plugin serves the panel on your PC, at `http://localhost:2950`. Only programs on your PC can reach it.

- **On the Xeneon Edge:** import `EdgeCockpit.icuewidget` in iCUE with the **+** above the widget list,
  and place it at size L or XL. Its settings change the background, the colors, where the dial screens
  go and whether you can move things by touch.
- **Editor:** open [http://localhost:2950/?edit](http://localhost:2950/?edit) in a browser to change,
  swap or clear keys and dials. You can also export and import layouts, and choose the language.

Slide on the strip to turn a dial, tap it for a touch and hold it for a long touch. The buttons turn
and press the dial. The layout is saved in `%APPDATA%\EdgeCockpit`, apart from your Stream Deck keys, and
the panel has its own global settings. To use another port, set the `EDGECOCKPIT_PANEL_PORT`
environment variable; `0` turns the panel off. The widget only works with port 2950.

If you use a phone with Stream Deck Mobile, use the official plugin: this fork changes that profile.

## You are in control

A key or dial sends an action only when you press or turn it. Telemetry changes what a key shows and
which page is open, and never sends an action. See [PRIVACY.md](PRIVACY.md) for the data it uses.

Help and rules: [security](SECURITY.md) · [contributing](CONTRIBUTING.md) · [changes](CHANGELOG.md) ·
[report a problem](https://github.com/AlexDeveOp/EdgeCockpit/issues)

## Build

You need Rust 1.95 or later, the Visual Studio Build Tools with "Desktop development with C++", and
[protoc](https://github.com/protocolbuffers/protobuf/releases) on your `PATH`. In Git Bash:

```bash
source scripts/env.sh
bash scripts/setup.sh      # once after cloning
cargo test --workspace
cargo xtask package        # writes dist/EdgeCockpit.streamDeckPlugin
npx icuewidget-cli package widget/EdgeCockpit   # writes the iCUE widget
```

[docs/UPSTREAM-README.md](docs/UPSTREAM-README.md) is the README of StarDeck v1.0.1. It describes the
keys, the tools and the code, which this fork keeps.

## Changes from StarDeck

Based on StarDeck v1.0.1. [CHANGELOG.md](CHANGELOG.md) lists every change.

## License

EdgeCockpit is source-available, free and for non-commercial Star Citizen use only, under the
[Star Citizen Developer Terms and Licence](LICENSE). The Star Citizen icons and the CIG font have
[their own license](tools/sc-icons/LICENSE.md). Third-party fonts and crates keep theirs: see
[NOTICE](NOTICE) and [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).

Star Citizen and StarDeck are trademarks of Cloud Imperium Games. Corsair, iCUE, Elgato and Stream
Deck are trademarks of Corsair. They are named only to describe compatibility.
