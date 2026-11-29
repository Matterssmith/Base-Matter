#!/usr/bin/env bash
# Pruebas offline. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
set -Eeuo pipefail
root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd -P)"
tmp="$(mktemp -d)"
trap 'rm -rf -- "$tmp"' EXIT
mkdir "$tmp/scripts"
cp "$root/scripts/matter-provider.sh" "$tmp/scripts/"
for kind in supervised verified; do
  printf '%s\n' '#!/usr/bin/env bash' 'printf "MOCK=%s:%s\n" "$(basename "$0")" "$*"' > "$tmp/scripts/matter-$kind-run.sh"
done
selector="$tmp/scripts/matter-provider.sh"
unset MATTER_WA_PROVIDER
bash -n "$selector"
[[ "$(bash "$selector")" == *'MOCK=matter-supervised-run.sh:' ]]
[[ "$(bash "$selector" --provider rust --check-only)" == *'MOCK=matter-verified-run.sh:--check-only' ]]
[[ "$(bash "$selector" --build-only)" == *'MOCK=matter-verified-run.sh:--build-only' ]]
[[ "$(MATTER_WA_PROVIDER=baileys bash "$selector" --provider rust)" == *'MOCK=matter-supervised-run.sh:' ]]
[[ "$(bash "$selector" --provider baileys --provider-status)" == *'MATTER_PROVIDER_BAILEYS=NOT_IMPLEMENTED'* ]]
for action in '' --check-only --build-only; do
  args=(--provider baileys)
  [[ -z "$action" ]] || args+=("$action")
  result=0
  output="$(bash "$selector" "${args[@]}" 2>&1)" || result=$?
  [[ "$result" == 3 && "$output" != *MOCK=* ]]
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
