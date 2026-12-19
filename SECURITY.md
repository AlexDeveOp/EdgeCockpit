# Security

## Report a vulnerability

Report security problems in EdgeCockpit
[privately on GitHub](https://github.com/AlexDeveOp/EdgeCockpit/security/advisories/new). Don't open a
public issue. You get an answer within 7 days, and a fix or a plan within 30.

Include the version, what an attacker can do and the steps to reproduce it. Don't send your telemetry
passphrase, account details or other private data, and remove them from logs.

If the problem is also in the official StarDeck plugin, report it to Cloud Imperium Games too, as
[its security policy](https://github.com/cig-oss/sc-stardeck-plugin/blob/main/SECURITY.md) says.

## Verify a download

Releases are built by GitHub Actions from a tag. Compare `Get-FileHash <file>` with `checksums.txt`, and
check where it was built with `gh attestation verify <file> --repo AlexDeveOp/EdgeCockpit`. Commits and
tags are signed, so treat one that GitHub shows as "Unverified" as suspicious.

## Supported versions

Only the latest version gets fixes.
