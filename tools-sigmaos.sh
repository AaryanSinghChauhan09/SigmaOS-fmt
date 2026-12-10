#!/usr/bin/env bash
set -euo pipefail

if command -v sigmaos-fmt >/dev/null 2>&1; then
    exec sigmaos-fmt "$@"
fi

repo_root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
exec cargo run --quiet --manifest-path "$repo_root/Cargo.toml" --bin sigmaos-fmt -- "$@"
