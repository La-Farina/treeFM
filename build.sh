#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
case $(uname -m) in aarch64|x86_64) ;; *) echo 'Unsupported architecture'; exit 1;; esac
rustc --edition=2021 -C opt-level=z -C panic=abort -C lto=fat -C codegen-units=1 -C strip=symbols -C relocation-model=static -C link-arg=-nostartfiles -C link-arg=-nodefaultlibs -C link-arg=-static -C link-arg=-no-pie src/main.rs -o treefm
