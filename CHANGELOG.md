# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/).

## [Unreleased]

Based on [StarDeck v1.0.1](https://github.com/cig-oss/sc-stardeck-plugin/releases/tag/v1.0.1).

### Added

- "EdgeCockpit Xeneon" profile: the Stream Deck widget of Corsair iCUE gets the 8x4 pages of the
  Stream Deck XL, with its folders and automatic page switching, in place of the 5x3 phone profile.
- `scripts/env.sh` and `scripts/setup.sh`, to build on Windows.

### Changed

- New name, plugin identifier, profile names and emblem, so that it installs next to StarDeck.
- B612 Mono (SIL Open Font License) replaces Audimat Mono, whose license isn't confirmed. The "Mono"
  font options keep their saved values.

### Removed

- The StarDeck emblem, the phone profile and the contributor agreement of Cloud Imperium Games.

### Security

- zip 9.10.0 replaces versions 2 and 6 in the build tools, which had known vulnerabilities. The plugin
  itself does not contain that library.
