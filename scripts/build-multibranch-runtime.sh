#!/usr/bin/env bash
set -euo pipefail
if [[ $# -ne 1 ]]; then
  echo "Usage: $0 stable|beta|alpha" >&2
  exit 2
fi
branch="$1"
case "$branch" in
  stable|beta|alpha) ;;
  *) echo "Usage: $0 stable|beta|alpha" >&2; exit 2 ;;
esac

root="$(cd "$(dirname "$0")/.." && pwd)"
if ! git -C "$root" diff --quiet || ! git -C "$root" diff --cached --quiet; then
  echo "Refusing to build a runtime from tracked uncommitted changes." >&2
  exit 1
fi

commit="$(git -C "$root" rev-parse HEAD)"
runtime_sha="$(printf 'matter-multibranch-runtime-v1:%s:%s' "$branch" "$commit" | sha1sum | awk '{print $1}')"
export MATTER_WA_BUILD_BRANCH="$branch"
export MATTER_WA_BUILD_SHA="$runtime_sha"

cargo build --locked --release --manifest-path "$root/Cargo.toml" --bin whatsapp-matter-control

destination="$root/target/multibranch/$branch"
umask 077
install -d -m 0700 "$destination"
install -m 0700 "$root/target/release/whatsapp-matter-control" "$destination/whatsapp-matter-control"
printf 'MATTER_WA_RUNTIME_BRANCH=%s\nMATTER_WA_RUNTIME_SHA=%s\n' "$branch" "$runtime_sha" > "$destination/runtime.env"
chmod 0600 "$destination/runtime.env"

printf 'Runtime profile: %s\nRuntime fingerprint: %s\nBinary: %s\nEnvironment: %s\n' \
  "$branch" "$runtime_sha" "$destination/whatsapp-matter-control" "$destination/runtime.env"
