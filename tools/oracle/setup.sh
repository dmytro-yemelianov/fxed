#!/usr/bin/env bash
set -euo pipefail

PFXR_COMMIT=7f7abbc34c438fa7925907645f360bbe1209a0b6
BFXR_COMMIT=5bd2f9420d5997d53e03697cb5a219f0ab087334

root="$(cd "$(dirname "$0")/../.." && pwd)"
mkdir -p "$root/refs"

clone_at() {
  local url=$1 dir=$2 commit=$3
  if [ ! -d "$root/refs/$dir/.git" ]; then
    git clone "$url" "$root/refs/$dir"
  fi
  git -C "$root/refs/$dir" fetch --quiet origin "$commit" || true
  git -C "$root/refs/$dir" checkout --quiet "$commit"
  echo "$dir @ $(git -C "$root/refs/$dir" rev-parse --short HEAD)"
}

clone_at https://github.com/achtaitaipai/pfxr pfxr "$PFXR_COMMIT"
clone_at https://github.com/increpare/bfxr2 bfxr2 "$BFXR_COMMIT"
