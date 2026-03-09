#!/usr/bin/env bash
# build.sh — WASM build script (Linux / macOS / WSL)
set -euo pipefail

PROFILE="--dev"
CRATE="all"
SERVE=0

for arg in "$@"; do
  case $arg in
    --release) PROFILE="--release" ;;
    --serve)   SERVE=1 ;;
    --renderer) CRATE="renderer" ;;
    --nlp)      CRATE="nlp" ;;
  esac
done

echo "=== Rust WASM Lab — Build Script ==="

command -v wasm-pack &>/dev/null || { echo "Install wasm-pack: https://rustwasm.github.io/wasm-pack/"; exit 1; }

if [[ "$CRATE" == "all" || "$CRATE" == "renderer" ]]; then
  echo "[1/2] Building wasm-renderer ..."
  wasm-pack build crates/wasm-renderer --target web $PROFILE
  echo "  -> crates/wasm-renderer/pkg/"
fi

if [[ "$CRATE" == "all" || "$CRATE" == "nlp" ]]; then
  echo "[2/2] Building nlp-lab ..."
  wasm-pack build crates/nlp-lab --target web $PROFILE
  echo "  -> crates/nlp-lab/pkg/"
fi

echo "Build complete!"

if [[ "$SERVE" -eq 1 ]]; then
  echo "Starting dev server on http://localhost:8080 ..."
  if command -v python3 &>/dev/null; then
    python3 -m http.server 8080
  elif command -v npx &>/dev/null; then
    npx serve . -p 8080
  else
    echo "Install Python 3 or Node.js to start a dev server."
  fi
fi
