#!/usr/bin/env bash
# Offline supervisor transition regressions; no real session, socket, host or service.
# Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
set -Eeuo pipefail
umask 077
source_root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd -P)"
tmp="$(mktemp -d)"
trap 'rm -rf -- "$tmp"' EXIT

die() { printf '%s\n' "$*" >&2; exit 1; }

fixture_snapshot() {
  local dest="$1/$2"
  mkdir -m 700 "$dest"
  printf '%s\n' "$2" > "$dest/revision"
  printf '%s\n' '# synthetic launcher (never executed)' > "$dest/launcher.sh"
  printf '%s\n' 'synthetic controller' > "$dest/whatsapp-matter-control"
  printf '%s\n' 'synthetic provider' > "$dest/matter-baileys-rust"
  chmod 700 "$dest/whatsapp-matter-control" "$dest/matter-baileys-rust"
  (cd "$dest" && sha256sum revision launcher.sh whatsapp-matter-control matter-baileys-rust > SHA256SUMS)
}

test_case() (
  local scenario="$1" fixture="$tmp/$1" old_sha new_sha recovery_dir expected_result expected_good expected_trace rc=0
  mkdir -p "$fixture/scripts"
  cp "$source_root/scripts/matter-baileys-maintenance.sh" "$fixture/scripts/"
  git -C "$fixture" init -q -b alpha
  git -C "$fixture" add scripts
  git -C "$fixture" -c user.name=Fixture -c user.email=fixture@example.invalid commit -qm old
  old_sha="$(git -C "$fixture" rev-parse HEAD)"
  git -C "$fixture" switch -qc candidate
  git -C "$fixture" -c user.name=Fixture -c user.email=fixture@example.invalid commit --allow-empty -qm candidate
  new_sha="$(git -C "$fixture" rev-parse HEAD)"
  git -C "$fixture" switch -q alpha
  export HOME="$fixture/home"
  recovery_dir="$HOME/.local/share/base-matter/branches/alpha/whatsapp-test/baileys-runtime-recovery"
  mkdir -p -m 700 "$recovery_dir"
  fixture_snapshot "$recovery_dir" "$old_sha"
  fixture_snapshot "$recovery_dir" "$new_sha"
  source "$fixture/scripts/matter-baileys-maintenance.sh"
  # Use real main, snapshot_valid, retry_count and atomic_text. Stub only
  # external runtime/build/sleep operations so nothing leaves this fixture.
  no_runtime() { return 0; }
  snapshot() { snapshot_valid "$recovery_dir/$1" || die "invalid initial snapshot"; }
  sleep() { printf '%s\n' "$1" >> "$fixture/delays"; }
  if [[ "$scenario" == interrupted-report ]]; then
    printf '%s\n' "$old_sha" > "$recovery_dir/last-good"
    printf '{}\n' > "$recovery_dir/pending.json"
  fi
  local invocations=0
  run_snapshot() {
    local revision="$1"
    snapshot_valid "$recovery_dir/$revision" || die "supervisor selected invalid snapshot"
    printf '%s\n' "$revision" >> "$fixture/trace"
    invocations=$((invocations + 1))
    case "$invocations" in
      1)
        [[ "$revision" == "$old_sha" ]] || die "wrong initial revision"
        if [[ "$scenario" != no-initial-auth ]]; then
          printf '%s\n' "$old_sha" > "$recovery_dir/connected"
        fi
        if [[ "$scenario" == interrupted-report ]]; then
          [[ "$(cat "$recovery_dir/result")" == interrupted ]] || die "interrupted report not marked"
          return 0
        fi
        printf '{}\n' > "$recovery_dir/pending.json"
        if [[ "$scenario" != restart-no-staged ]]; then
          printf '%s\n' "$new_sha" > "$recovery_dir/staged"
          git -C "$fixture" merge -q --ff-only candidate || die "fixture merge failed"
        fi
        if [[ "$scenario" == reload-staged ]]; then return 77; fi
        if [[ "$scenario" == corrupt ]]; then
          printf 'corrupted\n' > "$recovery_dir/$new_sha/matter-baileys-rust"
        fi
        return 75
        ;;
      2)
        if [[ "$scenario" == corrupt || "$scenario" == reload-staged || "$scenario" == restart-no-staged ]]; then
          [[ "$revision" == "$old_sha" ]] || die "maintenance selected unexpected revision"
          [[ ! -e "$recovery_dir/connected" ]] || die "old connection marker reused"
          if [[ "$scenario" == reload-staged ]]; then
            [[ "$(cat "$recovery_dir/staged")" == "$new_sha" ]] || die "reload consumed staged revision"
          fi
          return 0
        fi
        [[ "$revision" == "$new_sha" ]] || die "valid candidate not selected"
        [[ ! -e "$recovery_dir/connected" ]] || die "old connection marker reused"
        case "$scenario" in
          crash) return 1 ;;
          transport-before-auth) return 79 ;;
          generic-exhausted) printf '%s\n' "$new_sha" > "$recovery_dir/connected"; return 1 ;;
          unauthenticated-restart) return 75 ;;
          unauthenticated-reload) printf '%s\n' "$old_sha" > "$recovery_dir/connected"; return 77 ;;
          auth-rejected) return 78 ;;
          connected) printf '%s\n' "$new_sha" > "$recovery_dir/connected"; return 0 ;;
          transport) printf '%s\n' "$new_sha" > "$recovery_dir/connected"; return 79 ;;
          *) die "unknown scenario" ;;
        esac
        ;;
      3)
        if [[ "$scenario" == crash || "$scenario" == unauthenticated-restart || "$scenario" == unauthenticated-reload || "$scenario" == transport-before-auth ]]; then
          [[ "$revision" == "$old_sha" ]] || die "rollback did not select last-good"
        elif [[ "$scenario" == generic-exhausted ]]; then
          [[ "$revision" == "$new_sha" ]] || die "authenticated retry selected wrong revision"
          return 1
        elif [[ "$scenario" == transport ]]; then
          [[ "$revision" == "$new_sha" ]] || die "authenticated transport retry selected wrong revision"
        else
          die "unexpected third invocation"
        fi
        return 0
        ;;
      4)
        [[ "$scenario" == generic-exhausted && "$revision" == "$new_sha" ]] || die "unexpected fourth invocation"
        return 1 ;;
      *) die "unexpected invocation" ;;
    esac
  }
  main --run > "$fixture/supervisor.log" 2>&1 || rc=$?
  case "$scenario" in
    no-initial-auth) expected_result=failed; expected_good=""; expected_trace="$old_sha" ;;
    interrupted-report) expected_result=interrupted; expected_good="$old_sha"; expected_trace="$old_sha" ;;
    reload-staged) expected_result=reloaded; expected_good="$old_sha"; expected_trace="$(printf '%s\n' "$old_sha" "$old_sha")" ;;
    restart-no-staged) expected_result=restarted; expected_good="$old_sha"; expected_trace="$(printf '%s\n' "$old_sha" "$old_sha")" ;;
    generic-exhausted) expected_result=restarted; expected_good="$new_sha"; expected_trace="$(printf '%s\n' "$old_sha" "$new_sha" "$new_sha" "$new_sha")" ;;
    crash|unauthenticated-restart|unauthenticated-reload|transport-before-auth) expected_result=recovered; expected_good="$old_sha"; expected_trace="$(printf '%s\n' "$old_sha" "$new_sha" "$old_sha")" ;;
    corrupt) expected_result=failed; expected_good="$old_sha"; expected_trace="$(printf '%s\n' "$old_sha" "$old_sha")" ;;
    auth-rejected) expected_result=restarted; expected_good="$old_sha"; expected_trace="$(printf '%s\n' "$old_sha" "$new_sha")" ;;
    connected) expected_result=restarted; expected_good="$new_sha"; expected_trace="$(printf '%s\n' "$old_sha" "$new_sha")" ;;
    transport) expected_result=restarted; expected_good="$new_sha"; expected_trace="$(printf '%s\n' "$old_sha" "$new_sha" "$new_sha")" ;;
  esac
  if [[ "$scenario" == no-initial-auth ]]; then
    [[ "$rc" == 1 ]] || die "unauthenticated initial maintenance must fail"
    grep -Fq 'MAINTENANCE_WITHOUT_AUTH' "$fixture/supervisor.log"
  elif [[ "$scenario" == generic-exhausted ]]; then
    [[ "$rc" == 1 ]] || die "generic retry limit not enforced"
    grep -Fq 'RETRY_EXHAUSTED; STATUS=1' "$fixture/supervisor.log"
  elif [[ "$scenario" == auth-rejected ]]; then
    [[ "$rc" == 78 ]] || die "auth rejection must stop for operator"
    grep -Fq 'OPERATOR_REQUIRED; NO_PAIRING' "$fixture/supervisor.log"
  else
    [[ "$rc" == 0 ]] || die "unexpected supervisor status $rc"
  fi
  [[ "$(cat "$fixture/trace")" == "$expected_trace" ]] || die "wrong revision sequence"
  [[ "$(cat "$recovery_dir/result")" == "$expected_result" ]] || die "wrong maintenance result"
  if [[ -n "$expected_good" ]]; then
    [[ "$(cat "$recovery_dir/last-good")" == "$expected_good" ]] || die "wrong last-good"
  else
    [[ ! -e "$recovery_dir/last-good" ]] || die "unverified revision promoted"
  fi
  if [[ "$scenario" == unauthenticated-restart || "$scenario" == unauthenticated-reload ]]; then
    grep -Fq 'MAINTENANCE_WITHOUT_AUTH' "$fixture/supervisor.log"
  fi
  if [[ "$scenario" == transport ]]; then
    [[ "$(cat "$fixture/delays")" == 5 ]] || die "wrong transport retry delay"
  elif [[ "$scenario" == generic-exhausted ]]; then
    [[ "$(cat "$fixture/delays")" == "$(printf '5\n10')" ]] || die "wrong bounded retry delays"
  else
    [[ ! -e "$fixture/delays" ]] || die "unexpected retry delay"
  fi
  printf 'PASS: %s\n' "$scenario"
)

if [[ $# == 1 ]]; then
  test_case "$1"
else
  for scenario in crash corrupt auth-rejected connected transport unauthenticated-restart unauthenticated-reload no-initial-auth reload-staged restart-no-staged transport-before-auth interrupted-report generic-exhausted; do
    test_case "$scenario"
  done
fi
printf '%s\n' MATTER_BAILEYS_SUPERVISOR_TESTS=OK
