#!/usr/bin/env bash
# Deterministic, local SDK overlay. Never opens WhatsApp.
# Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
set -Eeuo pipefail
umask 077
root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd -P)"
target="$root/target/baileys-code-only"
rev=b91d902fddd1eb8856dadc2d64911d700bab4dab
sdk="$target/sdk-$rev"
if [[ -L "$root/target" || -L "$target" || -L "$sdk" || -L "$target/cargo-patch.toml" ]]; then
  printf '%s\n' 'Unsafe SDK overlay directory' >&2
  return 1 2>/dev/null || false
fi
mkdir -p "$target"
if [[ ! -d "$sdk" ]]; then
  staging="$(mktemp -d "$target/.sdk.XXXXXXXX")"
  git clone --quiet --no-checkout https://github.com/LuferOS/Baileys-Rust.git "$staging"
  # Upstream may replace its advertised history. Fetch only the pinned revision.
  if ! git -C "$staging" cat-file -e "$rev^{tree}" 2>/dev/null; then
    printf '%s\n' 'MATTER_BAILEYS_SDK=FETCH_PINNED_REVISION'
    if ! git -C "$staging" fetch --quiet --no-tags origin "$rev"; then
      printf '%s\n' 'MATTER_BAILEYS_SDK=PINNED_REVISION_UNAVAILABLE' >&2
      false
    fi
  fi
  git -C "$staging" cat-file -e "$rev^{tree}"
  git -C "$staging" checkout --quiet --detach "$rev"
  python3 "$root/scripts/patch-baileys-socket.py" "$staging" --apply
  mv -T -- "$staging" "$sdk"
fi
python3 "$root/scripts/patch-baileys-socket.py" "$sdk" --upgrade
python3 "$root/scripts/patch-baileys-socket.py" "$sdk" --check
python3 - "$sdk" "$target/cargo-patch.toml" <<'PY'
import json
import pathlib
import sys
pathlib.Path(sys.argv[2]).write_text('[patch."https://github.com/LuferOS/Baileys-Rust.git"]\nbaileys-rs = { path = ' + json.dumps(sys.argv[1]) + ' }\n')
PY
printf '%s\n' 'MATTER_BAILEYS_SDK_CONFIG=READY'
