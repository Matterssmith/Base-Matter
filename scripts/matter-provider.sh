#!/usr/bin/env bash
# Selector local de proveedores. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
set -Eeuo pipefail

main() {
  local root selected="${MATTER_WA_PROVIDER-baileys}" action="run" launcher
  root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd -P)" || return 1
  if [[ "${1-}" == --provider ]]; then
    if [[ $# -lt 2 ]]; then
      printf '%s\n' 'Falta el proveedor: baileys' >&2
      return 2
    fi
    selected="$2"
    shift 2
  fi
  case "$selected" in
    baileys) ;;
    *) printf '%s\n' 'Proveedor no disponible; use baileys' >&2; return 2 ;;
  esac
  if (( $# > 1 )); then
    printf '%s\n' 'Solo se admite una accion' >&2
    return 2
  fi
  case "${1-}" in
    '') action=run ;;
    --check-only|--build-only|--pilot-build|--pilot-check|--pilot-resume-only|--pilot-pair-code) action="$1" ;;
    --provider-status|--provider-list)
      printf 'MATTER_PROVIDER_SELECTED=%s\n' "$selected"
      printf '%s\n' 'MATTER_PROVIDER_RUST=RETIRED' 'MATTER_PROVIDER_BAILEYS=RUST_NORMAL_DEFAULT' 'MATTER_PROVIDER_LIVE_STATUS=NOT_CHECKED'
      return 0 ;;
    --help)
      printf '%s\n' 'cargo run -- [--provider baileys] [--check-only|--build-only|--pilot-build|--pilot-check|--pilot-resume-only|--pilot-pair-code|--provider-status|--provider-list|--help]' 'Default: baileys. The former WhatsApp-rust provider is retired; explicit selection is rejected. Baileys --check-only checks/tests LuferOS Baileys-Rust; --build-only performs the verified revision-bound build without connecting; normal startup resumes the verified Baileys session. Explicit --pilot-build/--pilot-check/--pilot-pair-code/--pilot-resume-only use isolated code-only enrollment and read-only command tests.'
      return 0 ;;
    *) printf '%s\n' 'Accion desconocida; use --help' >&2; return 2 ;;
  esac
  case "$selected" in
    baileys)
      if [[ "$action" == --pilot-* || "$action" == --build-only ]]; then
        # The public build route must produce the same revision-bound Eval artifacts as the supervisor.
        if [[ "$action" == --build-only ]]; then action=--pilot-build; fi
        launcher="$root/scripts/matter-baileys-pilot.sh"
        if [[ ! -f "$launcher" || -L "$launcher" ]]; then
          printf '%s\n' 'Lanzador piloto no disponible' >&2
          return 1
        fi
        bash "$launcher" "$action"
        return
      fi
      if [[ "$action" == --check-only ]]; then
        if ! command -v cargo >/dev/null 2>&1 || ! command -v protoc >/dev/null 2>&1 || ! command -v python3 >/dev/null 2>&1; then
          printf '%s\n' 'Cargo, protoc y python3 requeridos para Baileys-Rust' >&2
          return 3
        fi
        local manifest="$root/providers/baileys-rust/Cargo.toml"
        if [[ ! -f "$manifest" || -L "$manifest" ]]; then
          printf '%s\n' 'Manifest de Baileys-Rust no disponible' >&2
          return 3
        fi
        printf '%s\n' 'MATTER_PROVIDER_SELECTED=baileys' 'MATTER_PROVIDER_IMPLEMENTATION=LUFEROS_BAILEYS_RUST'
        printf '%s\n' 'MATTER_BAILEYS_CHECK=OFFLINE_ONLY'
        python3 "$root/scripts/matter-cargo-log.py" check --manifest-path "$manifest" --all-targets
        python3 "$root/scripts/matter-cargo-log.py" test --manifest-path "$manifest" --all-targets
        return
      fi
      bash "$root/scripts/matter-baileys-maintenance.sh" --run
      return ;;
  esac
}

main "$@"
