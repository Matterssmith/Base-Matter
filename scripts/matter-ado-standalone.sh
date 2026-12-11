#!/usr/bin/env bash
# Explicit ADO-only launcher. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
set -Eeuo pipefail
umask 077
fail() { printf 'MATTER_ADO_REFUSED=%s\n' "$1" >&2; return 1; }
main() {
  local root state recovery action fd lock
  root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd -P)"
  [[ "$(git -C "$root" symbolic-ref --quiet --short HEAD || :)" == ado-standalone && "$(hostname -s)" == instabox-se ]] || { fail 'requires ado-standalone branch on instabox-se'; return 1; }
  (( $# <= 1 )) || { fail 'one action only'; return 2; }
  case "${1-}" in
    '') action=--pilot-resume-only ;;
    --pair-code) [[ -t 0 && -t 1 ]] || { fail 'local TTY required'; return 1; }; action=--pilot-pair-code ;;
    --check-only) action=--pilot-check ;;
    --build-only) action=--pilot-build ;;
    *) fail 'use --pair-code, --check-only, --build-only or no argument'; return 2 ;;
  esac
  state="$HOME/.local/share/base-matter/branches/alpha/whatsapp-test"
  recovery="$state/baileys-runtime-recovery"
  [[ -d "$state" && ! -L "$state" && "$(stat -c '%a:%u' "$state")" == "700:$(id -u)" ]] || { fail 'existing private ADO state required'; return 1; }
  if [[ ! -e "$recovery" && ! -L "$recovery" ]]; then mkdir -m 700 "$recovery"; fi
  [[ -d "$recovery" && ! -L "$recovery" && "$(stat -c '%a:%u' "$recovery")" == "700:$(id -u)" ]] || { fail 'unsafe recovery directory'; return 1; }
  lock="$recovery/supervisor.lock"
  [[ ! -L "$lock" && ( ! -e "$lock" || ( -f "$lock" && -O "$lock" ) ) ]] || { fail 'unsafe supervisor lock'; return 1; }
  exec {fd}>>"$lock"
  flock -n "$fd" || { fail 'another supervisor is active'; return 1; }
  if pgrep -f '[w]hatsapp-matter-control.*--serve|[m]atter-baileys-rust.*--(resume-only|pair-code)|[w]hatsapp-matter-rust-provider.*--resume-only' >/dev/null 2>&1; then
    fail 'another runtime is active'; return 1
  fi
  export MATTER_ADO_STANDALONE=1 MATTER_WA_BAILEYS_PILOT=1 MATTER_WA_BAILEYS_NORMAL=0 MATTER_WA_BAILEYS_MAINTENANCE=0 MATTER_WA_SUPERVISED=0
  # ADO is the explicit HTML test host. Keep read-only admission and allow
  # at most one locally selected test group; never enable normal mode.
  export MATTER_WA_RICH_HTML=1 MATTER_WA_HTML_AUTOSEND=1 MATTER_WA_NATIVE_BUTTONS=1 MATTER_WA_MENU_LAB=1
  if [[ -n "${MATTER_WA_BAILEYS_TEST_GROUP:-}" ]]; then
    [[ "$MATTER_WA_BAILEYS_TEST_GROUP" =~ ^[0-9-]{1,100}@g\.us$ ]] || { fail 'invalid explicit test group'; return 1; }
    export MATTER_WA_BAILEYS_TEST_GROUP
  else
    unset MATTER_WA_BAILEYS_TEST_GROUP
  fi
  unset MATTER_WA_BAILEYS_PAIR_CODE MATTER_WA_RECOVERY_ROOT MATTER_WA_RUNNING_REVISION
  if [[ "$action" == --pilot-pair-code ]]; then export MATTER_WA_BAILEYS_PAIR_CODE=1; fi
  if [[ "$action" == --pilot-build ]]; then
    export CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_RELEASE_DEBUG=0
  fi
  bash "$root/scripts/matter-baileys-pilot.sh" "$action"
}
main "$@"
