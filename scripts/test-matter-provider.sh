#!/usr/bin/env bash
# Pruebas offline. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
set -Eeuo pipefail
root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd -P)"
tmp="$(mktemp -d)"
trap 'rm -rf -- "$tmp"' EXIT
mkdir -p "$tmp/scripts" "$tmp/providers/baileys-rust" "$tmp/bin"
cp "$root/providers/baileys-rust/Cargo.toml" "$tmp/providers/baileys-rust/"
printf '%s\n' '#!/usr/bin/env bash' 'printf "MOCK_CARGO=%s\n" "$*"' > "$tmp/bin/cargo"
printf '%s\n' '#!/usr/bin/env bash' 'printf "MOCK_PROTOC\n"' > "$tmp/bin/protoc"
chmod +x "$tmp/bin/cargo" "$tmp/bin/protoc"
export PATH="$tmp/bin:$PATH"
cp "$root/scripts/matter-provider.sh" "$root/scripts/matter-cargo-log.py" "$tmp/scripts/"
for kind in supervised verified; do
  printf '%s\n' '#!/usr/bin/env bash' 'printf "MOCK=%s:%s\n" "$(basename "$0")" "$*"' > "$tmp/scripts/matter-$kind-run.sh"
done
printf '%s\n' '#!/usr/bin/env bash' 'printf "MOCK_PILOT=%s\n" "$*"' > "$tmp/scripts/matter-baileys-pilot.sh"
printf '%s\n' '#!/usr/bin/env bash' 'printf "MOCK_SUPERVISOR=%s\n" "$*"' > "$tmp/scripts/matter-baileys-maintenance.sh"
selector="$tmp/scripts/matter-provider.sh"
unset MATTER_WA_PROVIDER
bash -n "$selector"
[[ "$(bash "$selector")" == "MOCK_SUPERVISOR=--run" ]]
[[ "$(bash "$selector" --provider rust)" == *'MOCK=matter-supervised-run.sh:' ]]
[[ "$(MATTER_WA_PROVIDER=rust bash "$selector")" == *'MOCK=matter-supervised-run.sh:' ]]
[[ "$(MATTER_WA_PROVIDER=rust bash "$selector" --provider baileys)" == "MOCK_SUPERVISOR=--run" ]]
[[ "$(bash "$selector" --provider-status)" == *'MATTER_PROVIDER_SELECTED=baileys'* ]]
[[ "$(bash "$selector" --help)" == *'Default: baileys.'* ]]
[[ "$(bash "$selector" --provider rust --check-only)" == *'MOCK=matter-verified-run.sh:--check-only' ]]
[[ "$(bash "$selector" --provider rust --build-only)" == *'MOCK=matter-verified-run.sh:--build-only' ]]
output="$(bash "$selector" --build-only)"
[[ "$output" == *'MOCK_CARGO=build --manifest-path '*'/providers/baileys-rust/Cargo.toml --release'* ]]
output="$(bash "$selector" --check-only)"
[[ "$output" == *'MOCK_CARGO=check --manifest-path '*'/providers/baileys-rust/Cargo.toml --all-targets'* ]]
[[ "$output" == *'MOCK_CARGO=test --manifest-path '*'/providers/baileys-rust/Cargo.toml --all-targets'* ]]
[[ "$(MATTER_WA_PROVIDER=baileys bash "$selector" --provider rust)" == *'MOCK=matter-supervised-run.sh:' ]]
[[ "$(bash "$selector" --provider baileys --provider-status)" == *'MATTER_PROVIDER_BAILEYS=RUST_NORMAL_DEFAULT'* ]]
output="$(bash "$selector" --provider baileys --check-only)"
[[ "$output" == *'MOCK_CARGO=check --manifest-path '*'/providers/baileys-rust/Cargo.toml --all-targets'* ]]
[[ "$output" == *'MOCK_CARGO=test --manifest-path '*'/providers/baileys-rust/Cargo.toml --all-targets'* ]]
output="$(bash "$selector" --provider baileys --build-only)"
[[ "$output" == *'MOCK_CARGO=build --manifest-path '*'/providers/baileys-rust/Cargo.toml --release'* ]]
[[ "$output" == *'MATTER_BAILEYS_BUILD=PILOT_ONLY'* ]]
[[ "$(bash "$selector" --provider baileys)" == "MOCK_SUPERVISOR=--run" ]]
[[ "$(MATTER_WA_PROVIDER=baileys bash "$selector")" == "MOCK_SUPERVISOR=--run" ]]
for action in --pilot-build --pilot-check --pilot-resume-only; do
  [[ "$(bash "$selector" --provider baileys "$action")" == "MOCK_PILOT=$action" ]]
  result=0
  output="$(bash "$selector" --provider rust "$action" 2>&1)" || result=$?
  [[ "$result" == 2 && "$output" != *MOCK_PILOT=* ]]
done
for invalid in 'unknown' '../../tmp' ''; do
  result=0
  output="$(bash "$selector" --provider "$invalid" 2>&1)" || result=$?
  [[ "$result" == 2 && "$output" != *MOCK=* ]]
done
result=0
output="$(bash "$selector" --check-only --build-only 2>&1)" || result=$?
[[ "$result" == 2 && "$output" != *MOCK=* ]]
printf '%s\n' 'MATTER_PROVIDER_TESTS=OK'
