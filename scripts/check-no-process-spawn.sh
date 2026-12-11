#!/usr/bin/env bash
set -euo pipefail
PATTERN='std::process::Command|Command::new|std::process::exit|reqwest'
# openrouter provider is the explicit network boundary (LLM HTTP client); keep core/game logic free of process/HTTP.
if grep -R -n -E "$PATTERN" crates/core/src crates/game/src \
  --exclude='openrouter.rs'; then
  echo "ERROR: game/core must not spawn processes or use HTTP client (except openrouter provider boundary)" >&2
  exit 1
fi
echo "OK: no process spawn and no HTTP client in game/core (openrouter boundary excluded)"
