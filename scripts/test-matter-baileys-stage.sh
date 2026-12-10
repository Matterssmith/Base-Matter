#!/usr/bin/env bash
# Exercise real Git fetch/fast-forward and stage protocol using local fixtures only.
# Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
set -Eeuo pipefail
umask 077
source_root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd -P)"
tmp="$(mktemp -d)"
trap 'rm -rf -- "$tmp"' EXIT
die() { printf '%s\n' "$*" >&2; return 1; }
git_fixture_commit() {
  command git -C "$1" -c user.name=Fixture -c user.email=fixture@example.invalid commit -qm "$2"
}
fixture() (
  local scenario="$1" fixture="$tmp/$1" old_sha new_sha status=0
  mkdir -p "$fixture"
  export HOME="$fixture/home" GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null
  mkdir -p "$HOME"
  command git init -q -b alpha "$fixture/upstream"
  printf 'old\n' > "$fixture/upstream/content"
  command git -C "$fixture/upstream" add content
  git_fixture_commit "$fixture/upstream" old
  old_sha="$(command git -C "$fixture/upstream" rev-parse HEAD)"
  command git clone -q "$fixture/upstream" "$fixture/checkout"
  printf 'new\n' > "$fixture/upstream/content"
  command git -C "$fixture/upstream" add content
  git_fixture_commit "$fixture/upstream" new
  new_sha="$(command git -C "$fixture/upstream" rev-parse HEAD)"
  root="$fixture/checkout"
  recovery="$fixture/recovery"
  mkdir -m 700 "$recovery" "$root/scripts"
  printf '%s\n' "$old_sha" > "$recovery/last-good"
  printf '%s\n' "$old_sha" > "$recovery/connected"
  printf 'old executable\n' > "$recovery/active-executable"
  cat > "$root/scripts/matter-baileys-pilot.sh" <<'PILOT'
#!/usr/bin/env bash
set -eu
[[ "$1" == --pilot-build ]]
printf '%s\n' called >> "$FIXTURE_ROOT/build-calls"
if [[ -e "$FIXTURE_ROOT/fail-build" ]]; then
  printf '%s\n' 'MATTER_CARGO_FAILURE_DETAIL=RUSTC:E0432' >&2
  exit 101
fi
git rev-parse HEAD > "$FIXTURE_ROOT/build-ready"
PILOT
  export FIXTURE_ROOT="$fixture"
  source "$source_root/scripts/matter-baileys-maintenance.sh"
  # The literal origin admission is substituted only for get-url.
  # All fetch, merge, ref, branch and diff operations run against real local Git.
  git() {
    if [[ "$#" == 5 && "$1" == -C && "$2" == "$root" && "$3" == remote && "$4" == get-url && "$5" == origin ]]; then
      if [[ "$scenario" == wrong-origin ]]; then
        printf '%s\n' 'https://example.invalid/other.git'
      else
        printf '%s\n' 'https://github.com/Matterssmith/Base-Matter.git'
      fi
    else
      command git "$@"
    fi
  }
  # Only the compiler/snapshot content is simulated; the separate release
  # rehearsal exercises the actual compiler and snapshot seal.
  snapshot() {
    [[ -f "$fixture/build-ready" ]] &&
      [[ "$(cat "$fixture/build-ready")" == "$1" ]] &&
      [[ "$(command git -C "$root" rev-parse HEAD)" == "$1" ]]
  }
  # stage launches the compiler from the real root's parent process; fixture
  # must run with checkout as cwd just as fixed_command sets it in the provider.
  cd "$root"
  case "$scenario" in
    dirty) printf 'dirty\n' > content ;;
    divergent)
      printf 'local\n' > content
      command git add content
      git_fixture_commit "$root" divergent ;;
    build-failure-retry) touch "$fixture/fail-build" ;;
    wrong-branch) command git switch -qc other ;;
    wrong-origin) ;;
    concurrent-stage)
      printf '%s\n' BUILD > "$recovery/update.phase"
      printf 'first update log\n' > "$recovery/update.log"
      printf '%s\n' "$old_sha" > "$recovery/staged"
      exec {held_fd}>"$recovery/stage.lock"
      flock -n "$held_fd" ;;
    unsafe-log)
      printf 'outside sentinel\n' > "$fixture/outside"
      ln -s "$fixture/outside" "$recovery/update.log" ;;
    failure-preserves-staged)
      printf '%s\n' "$old_sha" > "$recovery/staged"
      touch "$fixture/fail-build" ;;
  esac
  (stage --stage-report) > "$fixture/out" 2> "$fixture/err" || status=$?
  case "$scenario" in
    success)
      [[ "$status" == 0 ]] || die "stage failed"
      [[ "$(cat "$fixture/out")" == "$(printf '%s\n%s' "$old_sha" "$new_sha")" ]]
      [[ "$(cat "$recovery/staged")" == "$new_sha" ]]
      [[ "$(cat "$recovery/update.phase")" == VERIFIED ]] ;;
    dirty|wrong-branch|wrong-origin)
      [[ "$status" != 0 ]]
      grep -Fxq 'MATTER_UPDATE_FAILURE=PREFLIGHT:' "$fixture/err"
      [[ ! -e "$fixture/build-calls" && ! -e "$recovery/staged" ]]
      [[ "$(command git rev-parse HEAD)" == "$old_sha" ]] ;;
    divergent)
      [[ "$status" != 0 ]]
      grep -Fxq 'MATTER_UPDATE_FAILURE=FETCH:' "$fixture/err"
      [[ ! -e "$fixture/build-calls" && ! -e "$recovery/staged" ]]
      [[ "$(command git rev-parse HEAD)" != "$new_sha" ]] ;;
    concurrent-stage)
      [[ "$status" != 0 ]]
      grep -Fxq 'MATTER_UPDATE_FAILURE=PREFLIGHT:' "$fixture/err"
      [[ "$(cat "$recovery/update.phase")" == BUILD ]]
      [[ "$(cat "$recovery/update.log")" == 'first update log' ]]
      [[ "$(cat "$recovery/staged")" == "$old_sha" ]]
      [[ "$(command git rev-parse HEAD)" == "$old_sha" ]]
      [[ ! -e "$fixture/build-calls" ]]
      flock -u "$held_fd"
      exec {held_fd}>&-
      (stage --stage-report) > "$fixture/out" 2> "$fixture/err"
      [[ "$(cat "$recovery/staged")" == "$new_sha" ]]
      [[ "$(cat "$recovery/update.phase")" == VERIFIED ]]
      [[ "$(wc -l < "$fixture/build-calls")" == 1 ]] ;;
    unsafe-log)
      [[ "$status" != 0 ]]
      grep -Fxq 'MATTER_UPDATE_FAILURE=PREFLIGHT:' "$fixture/err"
      [[ -L "$recovery/update.log" && "$(cat "$fixture/outside")" == 'outside sentinel' ]]
      [[ ! -e "$fixture/build-calls" && ! -e "$recovery/staged" ]]
      [[ "$(command git rev-parse HEAD)" == "$old_sha" ]] ;;
    failure-preserves-staged)
      [[ "$status" == 101 ]]
      grep -Fxq "MATTER_UPDATE_FAILURE=BUILD:$new_sha" "$fixture/err"
      [[ "$(cat "$recovery/staged")" == "$old_sha" ]]
      [[ "$(command git rev-parse HEAD)" == "$new_sha" ]] ;;
    build-failure-retry)
      [[ "$status" == 101 ]]
      grep -Fxq "MATTER_UPDATE_FAILURE=BUILD:$new_sha" "$fixture/err"
      grep -Fxq 'MATTER_UPDATE_DETAIL=RUSTC:E0432' "$fixture/err"
      [[ ! -e "$recovery/staged" ]]
      [[ "$(command git rev-parse HEAD)" == "$new_sha" ]]
      rm -f "$fixture/fail-build"
      (stage --stage-report) > "$fixture/out" 2> "$fixture/err"
      [[ "$(cat "$fixture/out")" == "$(printf '%s\n%s' "$new_sha" "$new_sha")" ]]
      [[ "$(cat "$recovery/staged")" == "$new_sha" ]]
      [[ "$(wc -l < "$fixture/build-calls")" == 2 ]] ;;
    *) die "unexpected fixture" ;;
  esac
  [[ "$(cat "$recovery/last-good")" == "$old_sha" ]]
  [[ "$(cat "$recovery/connected")" == "$old_sha" ]]
  [[ "$(cat "$recovery/active-executable")" == 'old executable' ]]
  [[ ! -e "$recovery/pending.json" ]]
  printf 'PASS: %s\n' "$scenario"
)
for scenario in success dirty divergent build-failure-retry wrong-branch wrong-origin concurrent-stage unsafe-log failure-preserves-staged; do
  fixture "$scenario"
done
printf '%s\n' MATTER_UPDATE_STAGE_TESTS=OK
