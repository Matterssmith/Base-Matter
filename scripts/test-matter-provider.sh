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
printf '%s\n' '#!/usr/bin/env bash' 'printf "MOCK_SDK_OVERLAY=VERIFIED\n"' > "$tmp/scripts/matter-baileys-sdk.sh"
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
full_log="$tmp/target/baileys-logs/baileys-build.log"
[[ "$(bash "$selector" --build-only)" == "MOCK_PILOT=--pilot-build" ]]
output="$(bash "$selector" --check-only)"
[[ "$(cat "$full_log")" == *'MOCK_CARGO=--config '*'/target/baileys-code-only/cargo-patch.toml check --manifest-path '*'/providers/baileys-rust/Cargo.toml --all-targets --features code-enrollment'* ]]
[[ "$output" != *MOCK_CARGO=* && "$output" == *MOCK_SDK_OVERLAY=VERIFIED* ]]
[[ "$(cat "$full_log")" == *'MOCK_CARGO=--config '*'/target/baileys-code-only/cargo-patch.toml test --manifest-path '*'/providers/baileys-rust/Cargo.toml --all-targets --features code-enrollment'* ]]
[[ "$output" != *MOCK_CARGO=* && "$output" == *MOCK_SDK_OVERLAY=VERIFIED* ]]
[[ "$(MATTER_WA_PROVIDER=baileys bash "$selector" --provider rust)" == *'MOCK=matter-supervised-run.sh:' ]]
[[ "$(bash "$selector" --provider baileys --provider-status)" == *'MATTER_PROVIDER_BAILEYS=RUST_NORMAL_DEFAULT'* ]]
output="$(bash "$selector" --provider baileys --check-only)"
[[ "$(cat "$full_log")" == *'MOCK_CARGO=--config '*'/target/baileys-code-only/cargo-patch.toml check --manifest-path '*'/providers/baileys-rust/Cargo.toml --all-targets --features code-enrollment'* ]]
[[ "$output" != *MOCK_CARGO=* && "$output" == *MOCK_SDK_OVERLAY=VERIFIED* ]]
[[ "$(cat "$full_log")" == *'MOCK_CARGO=--config '*'/target/baileys-code-only/cargo-patch.toml test --manifest-path '*'/providers/baileys-rust/Cargo.toml --all-targets --features code-enrollment'* ]]
[[ "$output" != *MOCK_CARGO=* && "$output" == *MOCK_SDK_OVERLAY=VERIFIED* ]]
[[ "$(bash "$selector" --provider baileys --build-only)" == "MOCK_PILOT=--pilot-build" ]]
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

# SDK-only diagnostics must never include Matter warnings, other dependencies,
# unstructured errors or test output; a real failure must remain nonzero.
cat > "$tmp/bin/cargo" <<'MOCK'
#!/usr/bin/env bash
python3 - <<'PYMOCK'
import json
from pathlib import Path
root = Path.cwd()
# The mock derives the checkout from PATH instead of relying on the caller cwd.
import os
root = Path(os.environ["PATH"].split(os.pathsep)[0]).parent
for package, manifest, label in [
    ("path+file://" + str(root / "target/baileys-code-only/sdk") + "#baileys-rs@0.1.0", root / "target/baileys-code-only/sdk/Cargo.toml", "SDK_ONLY_WARNING"),
    ("git+https://github.com/LuferOS/Baileys-Rust.git?rev=123#baileys-rs@0.1.0", root / "git-checkout/Cargo.toml", "SDK_ONLY_ERROR"),
    ("path+file://" + str(root) + "#matter-baileys-rust@0.1.0", root / "providers/baileys-rust/Cargo.toml", "MATTER_PRIVATE_WARNING"),
    ("registry+https://github.com/rust-lang/crates.io-index#other@1.0.0", root / "other/Cargo.toml", "DEPENDENCY_WARNING"),
]:
    print(json.dumps({"reason":"compiler-message","package_id":package,"manifest_path":str(manifest),"message":{"level":"error" if label.endswith("ERROR") else "warning","rendered":label}}))
print("PRIVATE_TEST_OUTPUT")
import sys
print("   Compiling PRIVATE_PROGRESS", file=sys.stderr)
print("error: PRIVATE_CARGO_ERROR", file=sys.stderr)
PYMOCK
exit 17
MOCK
result=0
output="$(bash "$selector" --provider baileys --check-only 2>&1)" || result=$?
[[ "$result" == 17 ]]
sdk_log="$tmp/target/baileys-logs/baileys-sdk.log"
full_log="$tmp/target/baileys-logs/baileys-build.log"
grep -q SDK_ONLY_WARNING "$sdk_log"
grep -q SDK_ONLY_ERROR "$sdk_log"
! grep -Eq 'MATTER_PRIVATE|DEPENDENCY_WARNING|PRIVATE_TEST|PRIVATE_CARGO' "$sdk_log"
grep -q MATTER_PRIVATE_WARNING "$full_log"
grep -q PRIVATE_CARGO_ERROR "$full_log"
grep -q PRIVATE_TEST_OUTPUT "$full_log"
grep -q PRIVATE_PROGRESS "$full_log"
[[ "$output" == *SDK_ONLY_WARNING* && "$output" == *SDK_ONLY_ERROR* ]]
[[ "$output" == *MATTER_PRIVATE_WARNING* && "$output" == *PRIVATE_CARGO_ERROR* ]]
[[ "$output" != *PRIVATE_TEST_OUTPUT* && "$output" != *PRIVATE_PROGRESS* ]]

printf '%s\n' 'MATTER_PROVIDER_TESTS=OK'
