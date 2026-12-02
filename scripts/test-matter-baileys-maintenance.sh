#!/usr/bin/env bash
# Offline snapshot integrity regression. No WhatsApp, Vault, remote or real state.
# Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
set -Eeuo pipefail
umask 077
source "$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)/matter-baileys-maintenance.sh"
tmp="$(mktemp -d)"
trap 'rm -rf -- "$tmp"' EXIT
root="$tmp/source"
recovery="$tmp/recovery"
mkdir -p "$root/scripts" "$root/providers/baileys-rust" "$root/target/baileys-pilot/release"
mkdir -m 700 "$recovery"
git -C "$root" init -q -b alpha
printf 'launcher\n' > "$root/scripts/whatsapp-alpha-existing.sh"
cp "$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)/matter-eval-bundle.py" "$root/scripts/"
git -C "$root" add scripts
git -C "$root" -c user.name=Test -c user.email=test@example.invalid commit -qm fixture
sha="$(git -C "$root" rev-parse HEAD)"
target="$root/target/baileys-pilot"
lock="$root/providers/baileys-rust/Cargo.lock"
printf 'lock\n' > "$lock"
printf 'controller\n' > "$target/release/whatsapp-matter-control"
printf 'provider\n' > "$target/release/matter-baileys-rust"
chmod 700 "$target/release/"*
mkdir -p "$target/release/deps" "$target/release/build/native/out"
printf 'native\n' > "$target/release/build/native/out/libfixture.a"
for name in matter_base baileys_rs matter_baileys_rust prost tokio serde_json; do
  printf '%s\n' "$name" > "$target/release/deps/lib$name.rlib"
done
python3 - "$target" <<'PYFIXTURE'
import json, sys
from pathlib import Path
target = Path(sys.argv[1])
for name, libs in [("CORE", ["matter_base"]), ("SDK", ["baileys_rs", "matter_baileys_rust", "prost", "tokio", "serde_json"])]:
    (target / ("EVAL_" + name + ".json")).write_text(json.dumps({
        "sysroot": "/fixture/toolchain", "externs": {lib: "release/deps/lib" + lib + ".rlib" for lib in libs},
        "native": ["release/build/native/out"]
    }))
PYFIXTURE
printf '%s\n' "$sha" > "$target/BASE_SHA"
(cd "$target" && sha256sum release/whatsapp-matter-control release/matter-baileys-rust "$lock" > SHA256SUMS)
snapshot "$sha"
snapshot_valid "$recovery/$sha"
# Simulate an existing legacy snapshot without Eval, as made by an old supervisor.
mv "$recovery/$sha/eval" "$tmp/old-eval"
snapshot_valid "$recovery/$sha"
snapshot "$sha"
[[ -f "$recovery/$sha/eval/EVAL_SDK.json" ]]
snapshot_valid "$recovery/$sha"
# Rebuilding the workspace must never overwrite the running snapshot.
printf 'changed\n' > "$target/release/matter-baileys-rust"
snapshot_valid "$recovery/$sha"
[[ "$(cat "$recovery/$sha/matter-baileys-rust")" == provider ]]
# A candidate rebuild must not mutate the active Eval library.
printf 'new library\n' > "$target/release/deps/libmatter_base.rlib"
[[ "$(cat "$recovery/$sha/eval/release/deps/libmatter_base.rlib")" == matter_base ]]
snapshot_valid "$recovery/$sha"
printf 'tampered\n' > "$recovery/$sha/eval/release/deps/libmatter_base.rlib"
! snapshot_valid "$recovery/$sha"
printf 'matter_base\n' > "$recovery/$sha/eval/release/deps/libmatter_base.rlib"
snapshot_valid "$recovery/$sha"
# A corrupt snapshot and a malformed revision must fail closed.
printf 'tampered\n' > "$recovery/$sha/matter-baileys-rust"
! snapshot_valid "$recovery/$sha"
! snapshot ../other
! valid_sha ../../other
# Preserve the one-line wire contract used by already running providers.
old="$(printf '%040d' 1)"
new="$(printf '%040d' 2)"
[[ "$(stage_result --stage "$old" "$new")" == "$new" ]]
[[ "$(stage_result --stage-report "$old" "$new")" == "$(printf '%s\n%s' "$old" "$new")" ]]
! stage_result --stage invalid "$new"
code=0
failure="$(stage_failure BUILD "$new" 17 2>&1)" || code=$?
[[ "$code" == 17 && "$failure" == "MATTER_UPDATE_FAILURE=BUILD:$new" ]]
code=0
failure="$(stage_failure PREFLIGHT '/private/path' 2>&1)" || code=$?
[[ "$code" == 1 && "$failure" == "MATTER_UPDATE_FAILURE=PREFLIGHT:" ]]
printf '%s\n' MATTER_BAILEYS_MAINTENANCE_TESTS=OK
