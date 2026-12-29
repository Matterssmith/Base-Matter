#!/usr/bin/env bash
# Offline snapshot integrity regression. No WhatsApp, Vault, remote or real state.
# Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
set -Eeuo pipefail
umask 077
bash -n "$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)/matter-baileys-maintenance.sh"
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
# Only bounded typed diagnostics are forwarded, not private paths or output.
printf '%s\n' 'private /home/example/token' 'MATTER_CARGO_FAILURE_DETAIL=TEST:1:CLASSIC_TEMPLATE' 'MATTER_CARGO_FAILURE_DETAIL=RUSTC:/private/path' > "$recovery/update.log"
[[ "$(stage_detail BUILD "$recovery/update.log" 2>&1)" == 'MATTER_UPDATE_DETAIL=TEST:1:CLASSIC_TEMPLATE' ]]
printf '%s\n' 'MATTER_EVAL_BUNDLE_FAILED=/private/path' > "$recovery/update.log"
[[ "$(stage_detail SNAPSHOT "$recovery/update.log" 2>&1)" == 'MATTER_UPDATE_DETAIL=EVAL_BUNDLE' ]]
[[ -z "$(stage_detail BUILD "$recovery/update.log" 2>&1)" ]]
printf '%s\n' 'MATTER_CARGO_FAILURE_DETAIL=TEST:1:OTHER' 'MATTER_CARGO_FAILURE_CONTEXT=TEST:ASSERTION:status_works_while_off_and_global_defaults_are_not_masked_by_power' 'MATTER_CARGO_FAILURE_CONTEXT=TEST:PANIC:/private/path' > "$recovery/update.log"
[[ "$(stage_detail BUILD "$recovery/update.log" 2>&1)" == "$(printf '%s\n' 'MATTER_UPDATE_DETAIL=TEST:1:OTHER' 'MATTER_UPDATE_CONTEXT=TEST:ASSERTION:status_works_while_off_and_global_defaults_are_not_masked_by_power')" ]]
# The full failure protocol must preserve both the candidate and the typed detail.
printf '%s\n' 'MATTER_CARGO_FAILURE_DETAIL=RUSTC:E0432' 'MATTER_CARGO_FAILURE_DETAIL=RUSTC:E0432/private' > "$recovery/update.log"
code=0
failure="$(stage_failure BUILD "$new" 101 2>&1)" || code=$?
[[ "$code" == 101 && "$failure" == "$(printf 'MATTER_UPDATE_FAILURE=BUILD:%s\nMATTER_UPDATE_DETAIL=RUSTC:E0432' "$new")" ]]
# Reproduce the Cargo per-unit layout observed on idkbot (no release/deps).
python3 - "$target" <<'PYLAYOUT'
import json, sys
from pathlib import Path
target = Path(sys.argv[1])
deps = target / "release/deps"
for name in ("CORE", "SDK"):
    p = target / ("EVAL_" + name + ".json")
    m = json.loads(p.read_text())
    files = []
    for crate, old in m["externs"].items():
        new = Path("release/build") / crate / "fixture-hash/out" / Path(old).name
        (target / new).parent.mkdir(parents=True, exist_ok=True)
        (target / old).rename(target / new)
        m["externs"][crate] = str(new)
        files.append(str(new))
    transitive = Path("release/build") / name / "fixture-hash/out" / ("libtransitive_" + name + "-abc.rlib")
    (target / transitive).parent.mkdir(parents=True, exist_ok=True)
    (target / transitive).write_text("transitive " + name)
    m["dependencies"] = files + [str(transitive)]
    p.write_text(json.dumps(m))
deps.rmdir()
PYLAYOUT
python3 "$root/scripts/matter-eval-bundle.py" "$target" "$tmp/new-layout" "$sha"
(cd "$tmp/new-layout" && sha256sum --strict --check --status SHA256SUMS)
[[ "$(cat "$tmp/new-layout/release/deps/libtransitive_SDK-abc.rlib")" == 'transitive SDK' ]]
[[ -f "$tmp/new-layout/release/build/tokio/fixture-hash/out/libtokio.rlib" ]]
# Missing recorded transitive artifacts must still fail closed.
mv "$target/release/build/SDK/fixture-hash/out/libtransitive_SDK-abc.rlib" "$tmp/missing-lib"
! python3 "$root/scripts/matter-eval-bundle.py" "$target" "$tmp/broken-layout" "$sha"
[[ "$(retry_count 2 300 1)" == 1 ]]
[[ "$(retry_count 2 299 1)" == 3 ]]
[[ "$(retry_count 2 999 0)" == 3 ]]
[[ "$(retry_delay 1)" == 5 ]]
[[ "$(retry_delay 12)" == 60 ]]
[[ "$(retry_delay 99)" == 60 ]]
printf '%s\n' MATTER_BAILEYS_MAINTENANCE_TESTS=OK
