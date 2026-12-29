#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 1 ]]; then
  echo "Usage: $0 stable|beta|alpha" >&2
  exit 2
fi
branch="$1"
case "$branch" in stable|beta|alpha) ;; *) echo "Usage: $0 stable|beta|alpha" >&2; exit 2 ;; esac

if [[ -n "${GITHUB_REF_NAME:-}" ]]; then
  checked_out_branch="$GITHUB_REF_NAME"
else
  checked_out_branch="$(git branch --show-current)"
fi
if [[ "$checked_out_branch" != "$branch" ]]; then
  echo "Refusing cross-branch build: requested=$branch checkout=$checked_out_branch" >&2
  exit 4
fi

head_sha="$(git rev-parse HEAD)"
source_sha="${GITHUB_SHA:-$head_sha}"
if [[ "$source_sha" != "$head_sha" ]]; then
  echo "Refusing stale or mismatched checkout: HEAD=$head_sha expected=$source_sha" >&2
  exit 5
fi

target="$(rustc -vV | sed -n 's/^host: //p')"
if [[ -z "$target" ]]; then echo "Unable to determine Rust compilation target" >&2; exit 6; fi

export MATTER_WA_BUILD_BRANCH="$branch"
export MATTER_WA_BUILD_SHA="$source_sha"
cargo build --locked --release --bin whatsapp-matter-control

out="dist/multibranch/$branch"
mkdir -p "$out"
install -m 0755 target/release/whatsapp-matter-control "$out/whatsapp-matter-control"
(cd "$out" && sha256sum whatsapp-matter-control > SHA256SUMS)
{
  printf 'BRANCH=%s\n' "$branch"
  printf 'SOURCE_SHA=%s\n' "$source_sha"
  printf 'TARGET=%s\n' "$target"
} > "$out/BUILD_INFO"
echo "Built $branch controller from exact source revision $source_sha ($target)"
