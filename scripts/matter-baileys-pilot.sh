#!/usr/bin/env bash
# Isolated local Baileys pilot, explicit code pairing only; no legacy fallback.
# Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
set -Eeuo pipefail
umask 077

fail() { printf 'MATTER_BAILEYS_PILOT_REFUSED=%s\n' "$1" >&2; return 1; }

# Optional UI-only telemetry from the already locked maintenance process.
# A standalone pilot build has no progress file. Never affect build success.
build_progress() {
  local phase_file="${MATTER_UPDATE_PHASE_FILE:-}"
  [[ -n "$phase_file" && "$phase_file" == */update.phase && -f "$phase_file" && ! -L "$phase_file" ]] || return 0
  printf '%s\n' "$1" > "$phase_file" || :
}

main() {
  if [[ $# != 1 ]]; then fail 'one explicit pilot action required'; return 1; fi
  local root target revision action="$1"
  root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd -P)"
  local branch standalone=0
  branch="$(git -C "$root" symbolic-ref --quiet --short HEAD)"
  if [[ "$branch" == ado-standalone && "${MATTER_ADO_STANDALONE:-0}" == 1 && "$(hostname -s)" == instabox-se ]]; then
    standalone=1
  elif [[ "$branch" != alpha ]]; then
    fail 'alpha branch required (ADO requires explicit isolated profile)'; return 1
  fi
  if [[ "$standalone" == 1 && "$action" == --run ]]; then
    fail 'ADO permits only read-only resume'; return 1
  fi
  local lock="$root/providers/baileys-rust/Cargo.lock" untracked
  untracked="$(git -C "$root" ls-files --others --exclude-standard)"
  if [[ -L "$lock" || ( -e "$lock" && ! -f "$lock" ) ]]; then
    fail 'unsafe Baileys dependency lock'; return 1
  fi
  if ! git -C "$root" diff --quiet HEAD -- || [[ -n "$untracked" && "$untracked" != providers/baileys-rust/Cargo.lock ]]; then
    fail 'clean source checkout required'; return 1
  fi
  revision="$(git -C "$root" rev-parse HEAD)"
  target="$root/target/baileys-pilot"
  local controller="$target/release/whatsapp-matter-control"
  local provider="$target/release/matter-baileys-rust"
  local stamp="$target/BASE_SHA" sums="$target/SHA256SUMS"
  if [[ -L "$root/target" || -L "$target" || -L "$target/release" || -L "$stamp" || -L "$sums" ]]; then
    fail 'unsafe build directory'; return 1
  fi
  case "$action" in
    --pilot-build)
      command -v cargo >/dev/null && command -v protoc >/dev/null && command -v python3 >/dev/null || { fail 'Cargo, protoc and python3 required'; return 1; }
      mkdir -p "$target"
      rm -f -- "$stamp" "$sums" "$target/EVAL_CORE.json" "$target/EVAL_SDK.json"
      build_progress BUILD_BASE_TEST
      python3 "$root/scripts/matter-cargo-log.py" test --manifest-path "$root/Cargo.toml" --locked --target-dir "$target"
      build_progress BUILD_SDK
      bash "$root/scripts/matter-baileys-sdk.sh"
      local sdk_config="$root/target/baileys-code-only/cargo-patch.toml"
      build_progress BUILD_PROVIDER_TEST
      python3 "$root/scripts/matter-cargo-log.py" --config "$sdk_config" test --manifest-path "$root/providers/baileys-rust/Cargo.toml" --features code-enrollment --target-dir "$target"
      build_progress BUILD_CONTROLLER
      python3 "$root/scripts/matter-cargo-log.py" build --manifest-path "$root/Cargo.toml" --locked --release --bin whatsapp-matter-control --target-dir "$target"
      build_progress BUILD_EVAL
      CARGO_PROFILE_RELEASE_LTO=false MATTER_EVAL_ARTIFACTS="$target/EVAL_CORE.json" python3 "$root/scripts/matter-cargo-log.py" build --manifest-path "$root/Cargo.toml" --locked --release --lib --target-dir "$target"
      build_progress BUILD_PROVIDER
      MATTER_EVAL_ARTIFACTS="$target/EVAL_SDK.json" python3 "$root/scripts/matter-cargo-log.py" --config "$sdk_config" build --manifest-path "$root/providers/baileys-rust/Cargo.toml" --features code-enrollment --locked --release --target-dir "$target"
      build_progress BUILD_SEAL
      untracked="$(git -C "$root" ls-files --others --exclude-standard)"
      [[ "$(git -C "$root" rev-parse HEAD)" == "$revision" ]] && git -C "$root" diff --quiet HEAD -- && [[ -z "$untracked" || "$untracked" == providers/baileys-rust/Cargo.lock ]] && [[ -f "$lock" && ! -L "$lock" ]] || { fail 'source changed during build'; return 1; }
      (cd "$target" && sha256sum release/whatsapp-matter-control release/matter-baileys-rust "$lock" > SHA256SUMS)
      printf '%s\n' "$revision" > "$stamp"
      printf 'MATTER_BAILEYS_PILOT_BUILD=LOCAL_TESTED\nBASE_SHA=%s\n' "$revision"
      ;;
    --pilot-check|--pilot-resume-only|--pilot-pair-code|--run)
      if [[ ! -f "$stamp" || ! -f "$sums" || "$(cat "$stamp")" != "$revision" ||
            ! -x "$controller" || -L "$controller" || ! -x "$provider" || -L "$provider" ]]; then
        fail 'run --pilot-build on current alpha first'; return 1
      fi
      if ! (cd "$target" && sha256sum release/whatsapp-matter-control release/matter-baileys-rust "$lock" | cmp -s - SHA256SUMS); then
        fail 'pilot binary checksum mismatch'; return 1
      fi
      local mode=--check
      unset MATTER_WA_BAILEYS_NORMAL
      if [[ "$action" == --run ]]; then
        export MATTER_WA_BAILEYS_NORMAL=1
        unset MATTER_WA_BAILEYS_TEST_GROUP
        mode=--resume-only
      elif [[ "$action" == --pilot-resume-only ]]; then
        if [[ "${MATTER_WA_BAILEYS_PILOT:-0}" != 1 ]]; then
          fail 'explicit MATTER_WA_BAILEYS_PILOT=1 required'; return 1
        fi
        mode=--resume-only
      elif [[ "$action" == --pilot-pair-code ]]; then
        if [[ "${MATTER_WA_BAILEYS_PAIR_CODE:-0}" != 1 || ! -t 0 || ! -t 1 ]]; then
          fail 'explicit local code pairing required'; return 1
        fi
        mode=--pair-code
      fi
      # Never inherit a recovery checkout or enable remote maintenance.
      unset MATTER_WA_RECOVERY_ROOT MATTER_WA_RUNNING_REVISION
      export MATTER_WA_SUPERVISED=0 MATTER_WA_BAILEYS_LAUNCH=1
      if [[ "$standalone" == 1 ]]; then
        MATTER_WA_BAILEYS_NORMAL=0 MATTER_WA_BAILEYS_MAINTENANCE=0 bash "$root/scripts/whatsapp-alpha-existing.sh" "$mode" "$controller" "$provider"
      else
        bash "$root/scripts/whatsapp-alpha-existing.sh" "$mode" "$controller" "$provider" --vault-env /etc/base-matter/vault-alpha.env
      fi
      ;;
    *) fail 'unknown pilot action'; return 1 ;;
  esac
}
main "$@"
