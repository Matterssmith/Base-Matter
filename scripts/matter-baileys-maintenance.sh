#!/usr/bin/env bash
# Verified Baileys maintenance. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
set -Eeuo pipefail
umask 077
safe_dir() { [[ -d "$1" && ! -L "$1" && "$(stat -c '%a:%u' "$1")" == "700:$(id -u)" ]]; }
safe_file() { [[ -f "$1" && ! -L "$1" && "$(stat -c '%u' "$1")" == "$(id -u)" ]]; }
valid_sha() { [[ "$1" =~ ^[0-9a-f]{40}$ ]]; }
atomic_text() { local tmp; [[ ! -L "$1" ]] || return 1; tmp="$(mktemp "$1.XXXXXX")" || return 1; printf '%s\n' "$2" > "$tmp" && mv -T -- "$tmp" "$1"; }
no_runtime() { ! pgrep -f '[w]hatsapp-matter-control.*--serve|[w]hatsapp-matter-rust-provider.*--resume-only|[m]atter-baileys-rust.*--(resume-only|pair-code)' >/dev/null 2>&1; }
snapshot_valid() {
  local d="$1" f
  safe_dir "$d" && valid_sha "$(basename "$d")" || return 1
  for f in revision SHA256SUMS launcher.sh whatsapp-matter-control matter-baileys-rust; do safe_file "$d/$f" || return 1; done
  [[ "$(cat "$d/revision")" == "$(basename "$d")" && -x "$d/whatsapp-matter-control" && -x "$d/matter-baileys-rust" ]] || return 1
  [[ "$(cd "$d" && sha256sum revision launcher.sh whatsapp-matter-control matter-baileys-rust)" == "$(cat "$d/SHA256SUMS")" ]] || return 1
  # Legacy snapshots remain valid for rollback. New snapshots also carry Eval.
  if [[ -e "$d/eval" || -L "$d/eval" ]]; then
    safe_dir "$d/eval" && safe_file "$d/eval/SHA256SUMS" &&
      [[ "$(cat "$d/eval/BASE_SHA")" == "$(basename "$d")" ]] &&
      (cd "$d/eval" && sha256sum --strict --check --status SHA256SUMS) || return 1
  fi
}
snapshot() {
  local f sha="$1" target="$root/target/baileys-pilot" lock="$root/providers/baileys-rust/Cargo.lock" d="$recovery/$1" tmp actual
  valid_sha "$sha" && [[ "$(git -C "$root" rev-parse HEAD)" == "$sha" ]] || return 1
  git -C "$root" diff --quiet HEAD -- || return 1
  if [[ -e "$d" || -L "$d" ]]; then
    snapshot_valid "$d" || return 1
    if [[ -d "$d/eval" ]]; then return 0; fi
    # Repair a snapshot made by a supervisor from before Eval bundles.
    # Do not modify its executables or accept artifacts from another build.
    [[ ! -e "$d/eval" && ! -L "$d/eval" ]] || return 1
  fi
  for f in "$target/BASE_SHA" "$target/SHA256SUMS" "$target/release/whatsapp-matter-control" "$target/release/matter-baileys-rust" "$lock"; do safe_file "$f" || return 1; done
  [[ "$(cat "$target/BASE_SHA")" == "$sha" ]] || return 1
  actual="$(cd "$target" && sha256sum release/whatsapp-matter-control release/matter-baileys-rust "$lock")" || return 1
  [[ "$actual" == "$(cat "$target/SHA256SUMS")" ]] || return 1
  if [[ -d "$d" ]]; then
    cmp -s "$target/release/whatsapp-matter-control" "$d/whatsapp-matter-control" &&
      cmp -s "$target/release/matter-baileys-rust" "$d/matter-baileys-rust" || return 1
    tmp="$(mktemp -d "$recovery/.eval-repair.XXXXXX")" || return 1
    if ! { python3 "$root/scripts/matter-eval-bundle.py" "$target" "$tmp/eval" "$sha" &&
      (cd "$tmp/eval" && sha256sum --strict --check --status SHA256SUMS) &&
      [[ "$(git -C "$root" rev-parse HEAD)" == "$sha" ]] &&
      git -C "$root" diff --quiet HEAD -- &&
      cmp -s "$target/release/whatsapp-matter-control" "$d/whatsapp-matter-control" &&
      cmp -s "$target/release/matter-baileys-rust" "$d/matter-baileys-rust" &&
      mv -T --no-clobber "$tmp/eval" "$d/eval" &&
      [[ ! -e "$tmp/eval" ]]; }; then
      rm -rf -- "$tmp"
      return 1
    fi
    rmdir -- "$tmp" || return 1
    snapshot_valid "$d"
    return
  fi
  tmp="$(mktemp -d "$recovery/.snapshot.XXXXXX")" || return 1
  if ! { cp --reflink=auto "$target/release/whatsapp-matter-control" "$target/release/matter-baileys-rust" "$tmp/" &&
    python3 "$root/scripts/matter-eval-bundle.py" "$target" "$tmp/eval" "$sha" &&
    cp "$root/scripts/whatsapp-alpha-existing.sh" "$tmp/launcher.sh" &&
    printf '%s\n' "$sha" > "$tmp/revision" &&
    cmp -s "$target/release/whatsapp-matter-control" "$tmp/whatsapp-matter-control" &&
    cmp -s "$target/release/matter-baileys-rust" "$tmp/matter-baileys-rust" &&
    [[ "$(git -C "$root" rev-parse HEAD)" == "$sha" ]] &&
    git -C "$root" diff --quiet HEAD -- &&
    (cd "$tmp" && sha256sum revision launcher.sh whatsapp-matter-control matter-baileys-rust > SHA256SUMS) &&
    mv -T "$tmp" "$d"; }; then rm -rf -- "$tmp"; return 1; fi
  snapshot_valid "$d"
}
stage_result() {
  local protocol="$1" before="$2" after="$3"
  valid_sha "$before" && valid_sha "$after" || return 1
  case "$protocol" in
    --stage) printf '%s\n' "$after" ;;
    --stage-report) printf '%s\n%s\n' "$before" "$after" ;;
    *) return 2 ;;
  esac
}
# Export only typed diagnostic metadata; a missing Vault spool or uploader
# must never change the real build result, block rollback or expose raw logs.
publish_diagnostic() {
  local phase="$1" candidate="$2" code="$3"
  if [[ -n "${root:-}" && -n "${recovery:-}" && -f "$root/scripts/matter-vault-diagnostics.py" ]]; then
    python3 "$root/scripts/matter-vault-diagnostics.py" --recovery "$recovery" --phase "$phase" --candidate "$candidate" --code "$code" >/dev/null 2>&1 || printf '%s\n' 'MATTER_DIAGNOSTIC_STATUS=NOT_EXPORTED' >&2
  fi
  return 0
}
# Fixed machine-readable failure metadata; no raw compiler output on IPC.
stage_detail() {
  local phase="$1" log="$2" detail
  safe_file "$log" || return 0
  case "$phase" in
    BUILD)
      detail="$(grep -E '^MATTER_CARGO_FAILURE_DETAIL=(RUSTC:(E[0-9]{4}|NONE)|TEST:[1-9][0-9]{0,5}:(CLASSIC_TEMPLATE|OTHER)|CARGO)
  local phase="$1" candidate="${2:-}" code="${3:-1}"
  if ! valid_sha "$candidate"; then candidate=""; fi
  publish_diagnostic "$phase" "$candidate" "$code"
  printf 'MATTER_UPDATE_FAILURE=%s:%s\n' "$phase" "$candidate" >&2
  if [[ -n "${recovery:-}" && -n "$candidate" ]]; then stage_detail "$phase" "$recovery/update.log"; fi
  return "$code"
}
stage() {
  local protocol="$1" fd before after url code
  [[ ! -L "$recovery/stage.lock" && ! -L "$recovery/update.log" && ! -L "$recovery/update.phase" ]] || { stage_failure PREFLIGHT; return; }
  exec {fd}>"$recovery/stage.lock" || { stage_failure PREFLIGHT; return; }
  flock -n "$fd" || { stage_failure PREFLIGHT; return; }
  [[ "$(git -C "$root" symbolic-ref --quiet --short HEAD)" == alpha ]] || { stage_failure PREFLIGHT; return; }
  printf '%s\n' PREFLIGHT > "$recovery/update.phase"
  git -C "$root" diff --quiet HEAD -- || { stage_failure PREFLIGHT; return; }
  url="$(git -C "$root" remote get-url origin)" || { stage_failure PREFLIGHT; return; }
  case "$url" in https://github.com/Matterssmith/Base-Matter|https://github.com/Matterssmith/Base-Matter.git|git@github.com:Matterssmith/Base-Matter.git) ;; *) stage_failure PREFLIGHT; return;; esac
  before="$(git -C "$root" rev-parse HEAD)" || { stage_failure PREFLIGHT; return; }
  printf '%s\n' FETCH > "$recovery/update.phase"
  if (cd "$root" && GIT_TERMINAL_PROMPT=0 timeout 60s git fetch --no-tags origin refs/heads/alpha:refs/remotes/origin/alpha && git merge-base --is-ancestor HEAD refs/remotes/origin/alpha && git merge --ff-only refs/remotes/origin/alpha) >"$recovery/update.log" 2>&1; then
    :
  else
    code=$?; stage_failure FETCH "" "$code"; return
  fi
  after="$(git -C "$root" rev-parse HEAD)" || { stage_failure FETCH; return; }
  printf '%s\n' BUILD > "$recovery/update.phase"
  if ! snapshot "$after"; then
    if bash "$root/scripts/matter-baileys-pilot.sh" --pilot-build >>"$recovery/update.log" 2>&1; then
      :
    else
      code=$?; stage_failure BUILD "$after" "$code"; return
    fi
    printf '%s\n' SNAPSHOT > "$recovery/update.phase"
    snapshot "$after" >>"$recovery/update.log" 2>&1 || { stage_failure SNAPSHOT "$after"; return; }
  fi
  atomic_text "$recovery/staged" "$after" || { stage_failure STAGE "$after"; return; }
  printf '%s\n' VERIFIED > "$recovery/update.phase"
  publish_diagnostic VERIFIED "$after" 0
  stage_result "$protocol" "$before" "$after"
}

run_snapshot() {
  local sha="$1" d="$recovery/$1"
  snapshot_valid "$d" && no_runtime || return 1
  printf 'MATTER_BAILEYS_ACTIVE_SHA=%s\n' "$sha"
  if [[ -d "$d/eval" ]]; then
    printf 'MATTER_EVAL_BUNDLE=VERIFIED\n'
  else
    printf 'MATTER_EVAL_BUNDLE=UNAVAILABLE_LEGACY_SNAPSHOT\n' >&2
  fi
  MATTER_WA_BAILEYS_LAUNCH=1 MATTER_WA_BAILEYS_NORMAL=1 MATTER_WA_SUPERVISED=0 \
  MATTER_WA_BAILEYS_MAINTENANCE=1 MATTER_WA_BAILEYS_ROOT="$root" MATTER_WA_BAILEYS_REVISION="$sha" \
  MATTER_WA_RECOVERY_ROOT="$root" bash "$d/launcher.sh" --resume-only "$d/whatsapp-matter-control" "$d/matter-baileys-rust" --vault-env /etc/base-matter/vault-alpha.env
}
main() {
  root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd -P)"
  state="$HOME/.local/share/base-matter/branches/alpha/whatsapp-test"
  recovery="$state/baileys-runtime-recovery"
  safe_dir "$state" || return 1
  if [[ ! -e "$recovery" && ! -L "$recovery" ]]; then mkdir -m 700 "$recovery"; fi
  safe_dir "$recovery" || return 1
  if [[ $# == 1 && ( "${1-}" == --stage || "${1-}" == --stage-report ) ]]; then stage "$1"; return; fi
  [[ "${1-}" == --run && $# == 1 ]] || return 2
  local active good="" status fd next failures=0 request="$recovery/pending.json" result="$recovery/result" connected="$recovery/connected"
  [[ ! -L "$recovery/supervisor.lock" && ! -L "$request" && ! -L "$result" && ! -L "$connected" ]] || return 1
  exec {fd}>"$recovery/supervisor.lock"
  flock -n "$fd" && no_runtime || return 1
  if safe_file "$recovery/last-good"; then good="$(cat "$recovery/last-good")"; valid_sha "$good" && snapshot_valid "$recovery/$good" || return 1; fi
  if safe_file "$request" && [[ ! -e "$result" ]]; then atomic_text "$result" interrupted; fi
  if [[ ! -e "$request" && -f "$result" && ! -L "$result" ]]; then rm -f -- "$result"; fi
  active="$(git -C "$root" rev-parse HEAD)"
  if ! snapshot "$active"; then
    if ! (bash "$root/scripts/matter-baileys-pilot.sh" --pilot-build && snapshot "$active"); then
      [[ -n "$good" ]] || return 1
      active="$good"
    fi
  fi
  while true; do
    [[ "$(git -C "$root" symbolic-ref --quiet --short HEAD)" == alpha ]] || return 1
    rm -f -- "$connected"
    status=0
    run_snapshot "$active" || status=$?
    if safe_file "$connected" && [[ "$(cat "$connected")" == "$active" ]]; then good="$active"; atomic_text "$recovery/last-good" "$good"; fi
    case "$status" in
      75|77)
        safe_file "$request" || return 1
        good="$active"
        atomic_text "$recovery/last-good" "$good"
        next="$active"
        if [[ "$status" == 75 ]] && safe_file "$recovery/staged"; then
          next="$(cat "$recovery/staged")"
          if ! valid_sha "$next" || ! snapshot_valid "$recovery/$next" || [[ "$next" != "$(git -C "$root" rev-parse HEAD)" ]]; then next="$active"; atomic_text "$result" failed; else atomic_text "$result" restarted; fi
        elif [[ "$status" == 77 ]]; then atomic_text "$result" reloaded
        else atomic_text "$result" restarted
        fi
        active="$next"; failures=0 ;;
      0|130|143) return "$status" ;;
      *)
        if [[ -n "$good" && "$good" != "$active" ]]; then
          active="$good"; failures=0
          if safe_file "$request"; then atomic_text "$result" recovered; fi
        else
          failures=$((failures + 1))
          (( failures <= 2 )) || return "$status"
          sleep "$((failures * 5))"
        fi ;;
    esac
  done
}
if [[ "${BASH_SOURCE[0]}" == "$0" ]]; then main "$@"; fi
 "$log" | tail -n 1)" || true
      if [[ -n "$detail" ]]; then
        printf 'MATTER_UPDATE_DETAIL=%s\n' "${detail#MATTER_CARGO_FAILURE_DETAIL=}" >&2
      fi
      ;;
    SNAPSHOT)
      if grep -q '^MATTER_EVAL_BUNDLE_FAILED=' "$log"; then
        printf '%s\n' 'MATTER_UPDATE_DETAIL=EVAL_BUNDLE' >&2
      fi
      ;;
  esac
  return 0
}
stage_failure() {
  local phase="$1" candidate="${2:-}" code="${3:-1}"
  if ! valid_sha "$candidate"; then candidate=""; fi
  publish_diagnostic "$phase" "$candidate" "$code"
  printf 'MATTER_UPDATE_FAILURE=%s:%s\n' "$phase" "$candidate" >&2
  return "$code"
}
stage() {
  local protocol="$1" fd before after url code
  [[ ! -L "$recovery/stage.lock" && ! -L "$recovery/update.log" && ! -L "$recovery/update.phase" ]] || { stage_failure PREFLIGHT; return; }
  exec {fd}>"$recovery/stage.lock" || { stage_failure PREFLIGHT; return; }
  flock -n "$fd" || { stage_failure PREFLIGHT; return; }
  [[ "$(git -C "$root" symbolic-ref --quiet --short HEAD)" == alpha ]] || { stage_failure PREFLIGHT; return; }
  printf '%s\n' PREFLIGHT > "$recovery/update.phase"
  git -C "$root" diff --quiet HEAD -- || { stage_failure PREFLIGHT; return; }
  url="$(git -C "$root" remote get-url origin)" || { stage_failure PREFLIGHT; return; }
  case "$url" in https://github.com/Matterssmith/Base-Matter|https://github.com/Matterssmith/Base-Matter.git|git@github.com:Matterssmith/Base-Matter.git) ;; *) stage_failure PREFLIGHT; return;; esac
  before="$(git -C "$root" rev-parse HEAD)" || { stage_failure PREFLIGHT; return; }
  printf '%s\n' FETCH > "$recovery/update.phase"
  if (cd "$root" && GIT_TERMINAL_PROMPT=0 timeout 60s git fetch --no-tags origin refs/heads/alpha:refs/remotes/origin/alpha && git merge-base --is-ancestor HEAD refs/remotes/origin/alpha && git merge --ff-only refs/remotes/origin/alpha) >"$recovery/update.log" 2>&1; then
    :
  else
    code=$?; stage_failure FETCH "" "$code"; return
  fi
  after="$(git -C "$root" rev-parse HEAD)" || { stage_failure FETCH; return; }
  printf '%s\n' BUILD > "$recovery/update.phase"
  if ! snapshot "$after"; then
    if bash "$root/scripts/matter-baileys-pilot.sh" --pilot-build >>"$recovery/update.log" 2>&1; then
      :
    else
      code=$?; stage_failure BUILD "$after" "$code"; return
    fi
    printf '%s\n' SNAPSHOT > "$recovery/update.phase"
    snapshot "$after" >>"$recovery/update.log" 2>&1 || { stage_failure SNAPSHOT "$after"; return; }
  fi
  atomic_text "$recovery/staged" "$after" || { stage_failure STAGE "$after"; return; }
  printf '%s\n' VERIFIED > "$recovery/update.phase"
  publish_diagnostic VERIFIED "$after" 0
  stage_result "$protocol" "$before" "$after"
}

run_snapshot() {
  local sha="$1" d="$recovery/$1"
  snapshot_valid "$d" && no_runtime || return 1
  printf 'MATTER_BAILEYS_ACTIVE_SHA=%s\n' "$sha"
  if [[ -d "$d/eval" ]]; then
    printf 'MATTER_EVAL_BUNDLE=VERIFIED\n'
  else
    printf 'MATTER_EVAL_BUNDLE=UNAVAILABLE_LEGACY_SNAPSHOT\n' >&2
  fi
  MATTER_WA_BAILEYS_LAUNCH=1 MATTER_WA_BAILEYS_NORMAL=1 MATTER_WA_SUPERVISED=0 \
  MATTER_WA_BAILEYS_MAINTENANCE=1 MATTER_WA_BAILEYS_ROOT="$root" MATTER_WA_BAILEYS_REVISION="$sha" \
  MATTER_WA_RECOVERY_ROOT="$root" bash "$d/launcher.sh" --resume-only "$d/whatsapp-matter-control" "$d/matter-baileys-rust" --vault-env /etc/base-matter/vault-alpha.env
}
main() {
  root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd -P)"
  state="$HOME/.local/share/base-matter/branches/alpha/whatsapp-test"
  recovery="$state/baileys-runtime-recovery"
  safe_dir "$state" || return 1
  if [[ ! -e "$recovery" && ! -L "$recovery" ]]; then mkdir -m 700 "$recovery"; fi
  safe_dir "$recovery" || return 1
  if [[ $# == 1 && ( "${1-}" == --stage || "${1-}" == --stage-report ) ]]; then stage "$1"; return; fi
  [[ "${1-}" == --run && $# == 1 ]] || return 2
  local active good="" status fd next failures=0 request="$recovery/pending.json" result="$recovery/result" connected="$recovery/connected"
  [[ ! -L "$recovery/supervisor.lock" && ! -L "$request" && ! -L "$result" && ! -L "$connected" ]] || return 1
  exec {fd}>"$recovery/supervisor.lock"
  flock -n "$fd" && no_runtime || return 1
  if safe_file "$recovery/last-good"; then good="$(cat "$recovery/last-good")"; valid_sha "$good" && snapshot_valid "$recovery/$good" || return 1; fi
  if safe_file "$request" && [[ ! -e "$result" ]]; then atomic_text "$result" interrupted; fi
  if [[ ! -e "$request" && -f "$result" && ! -L "$result" ]]; then rm -f -- "$result"; fi
  active="$(git -C "$root" rev-parse HEAD)"
  if ! snapshot "$active"; then
    if ! (bash "$root/scripts/matter-baileys-pilot.sh" --pilot-build && snapshot "$active"); then
      [[ -n "$good" ]] || return 1
      active="$good"
    fi
  fi
  while true; do
    [[ "$(git -C "$root" symbolic-ref --quiet --short HEAD)" == alpha ]] || return 1
    rm -f -- "$connected"
    status=0
    run_snapshot "$active" || status=$?
    if safe_file "$connected" && [[ "$(cat "$connected")" == "$active" ]]; then good="$active"; atomic_text "$recovery/last-good" "$good"; fi
    case "$status" in
      75|77)
        safe_file "$request" || return 1
        good="$active"
        atomic_text "$recovery/last-good" "$good"
        next="$active"
        if [[ "$status" == 75 ]] && safe_file "$recovery/staged"; then
          next="$(cat "$recovery/staged")"
          if ! valid_sha "$next" || ! snapshot_valid "$recovery/$next" || [[ "$next" != "$(git -C "$root" rev-parse HEAD)" ]]; then next="$active"; atomic_text "$result" failed; else atomic_text "$result" restarted; fi
        elif [[ "$status" == 77 ]]; then atomic_text "$result" reloaded
        else atomic_text "$result" restarted
        fi
        active="$next"; failures=0 ;;
      0|130|143) return "$status" ;;
      *)
        if [[ -n "$good" && "$good" != "$active" ]]; then
          active="$good"; failures=0
          if safe_file "$request"; then atomic_text "$result" recovered; fi
        else
          failures=$((failures + 1))
          (( failures <= 2 )) || return "$status"
          sleep "$((failures * 5))"
        fi ;;
    esac
  done
}
if [[ "${BASH_SOURCE[0]}" == "$0" ]]; then main "$@"; fi
