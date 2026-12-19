#!/usr/bin/env bash
# Draws the generated art and writes the manifest and profiles. Run once after cloning.
set -euo pipefail
cargo xtask generate || true # writes manifest.json, then stops on the missing art
for step in placeholder-art brand-art ann-art asset-art generate; do cargo xtask "$step"; done
