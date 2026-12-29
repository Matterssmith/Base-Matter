#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 1 ]]; then
  echo "Usage: $0 stable|beta|alpha" >&2
  exit 2
fi

branch="$1"
case "$branch" in
  stable) source_sha="0a33ccdb25bb5bb46fdee482002b395619612f2b" ;;
  beta) source_sha="9fa08cb851ef6cebba29723759e6d02452c90193" ;;
  alpha) source_sha="68a52f2219ac5824c6c7688437a699f1b01fd4c2" ;;
  *) echo "Usage: $0 stable|beta|alpha" >&2; exit 2 ;;
esac

# Fail closed: the runtime adapter currently exists only in the feature snapshot.
# No pinned official source tree has a verified, reproducible multibranch overlay.
printf 'Refusing %s runtime build from source %s: source-authentic adapter is not implemented.\n' "$branch" "$source_sha" >&2
printf 'No artifact was created; feature-branch profiles are not official branch builds.\n' >&2
exit 3
