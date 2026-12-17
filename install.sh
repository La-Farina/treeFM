#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
bash build.sh
mkdir -p "$HOME/.local/bin"
install -m 755 treefm "$HOME/.local/bin/treefm"
