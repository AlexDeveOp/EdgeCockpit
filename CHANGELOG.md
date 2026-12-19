# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.1.0] - 2026-12-19

Based on [StarDeck v1.0.1](https://github.com/cig-oss/sc-stardeck-plugin/releases/tag/v1.0.1).

### Added

- "EdgeCockpit Xeneon" profile: the Stream Deck widget of Corsair iCUE gets the 8x4 pages of the
  Stream Deck XL, with its folders and automatic page switching, in place of the 5x3 phone profile.
- Panel: a virtual Stream Deck + XL with 36 keys and six dials with their touch strip, served by the
  plugin on this PC, with an iCUE widget and an editor in English and Spanish. It can import layouts
  made with the official plugin's actions.
- `scripts/env.sh` and `scripts/setup.sh`, to build on Windows.

### Changed

- New name, plugin identifier, profile names and emblem, so that it installs next to StarDeck.
- B612 Mono (SIL Open Font License) replaces Audimat Mono, whose license isn't confirmed. The "Mono"
  font options keep their saved values.
- If you decline the plugin's profile, it stops asking at every change of seat. **Install** asks again.

### Removed

- The StarDeck emblem, the phone profile and the contributor agreement of Cloud Imperium Games.

### Security

- zip 9.10.0 replaces versions 2 and 6 in the build tools, which had known vulnerabilities. The plugin
  itself does not contain that library.
- h2, serde_json, tokio, rustix and pulldown-cmark are up to date, which closes their RustSec advisories.
- jiff, skrifa and harfrust replace chrono, ttf-parser and rustybuzz, which are no longer maintained.

[Unreleased]: https://github.com/AlexDeveOp/EdgeCockpit/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/AlexDeveOp/EdgeCockpit/releases/tag/v0.1.0
