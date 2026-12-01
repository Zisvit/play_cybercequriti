#!/usr/bin/env bash
set -euo pipefail
PATTERN='std::process::Command|Command::new|std::process::exit|reqwest'
if grep -R -n -E "$PATTERN" crates/core/src crates/game/src; then
  echo "ERROR: game/core must not spawn processes or use HTTP client" >&2
  exit 1
fi
echo "OK: no process spawn and no HTTP client in game code"
