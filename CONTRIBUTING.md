# Contributing

Issues and pull requests are welcome, in English or Spanish.

- Keep each pull request to one change, and say how you tested it.
- Run `cargo fmt --check`, `cargo clippy --workspace --all-targets` and `cargo test --workspace`.
- Add a line to [CHANGELOG.md](CHANGELOG.md).
- Don't edit generated files. Change the source tables and run `cargo xtask generate`.
- Don't add game art, logos, fonts or other material that you can't license.
- Telemetry must never trigger a game action: sections 4 and 5 of the [LICENSE](LICENSE) apply.
- Don't include passphrases, player names or other private data.

Contributions are shared under the same terms as the project.
