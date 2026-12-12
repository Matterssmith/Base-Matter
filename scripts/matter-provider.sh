#!/usr/bin/env bash
# Selector local de proveedores. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
set -Eeuo pipefail

main() {
  local root selected="${MATTER_WA_PROVIDER-baileys}" action="run" launcher
  root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd -P)" || return 1
  if [[ "${1-}" == --provider ]]; then
    if [[ $# -lt 2 ]]; then
      printf '%s\n' 'Falta el proveedor: rust o baileys' >&2
      return 2
    fi
    selected="$2"
    shift 2
  fi
  case "$selected" in
    rust|baileys) ;;
    *) printf '%s\n' 'Proveedor desconocido; use rust o baileys' >&2; return 2 ;;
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
      printf '%s\n' 'MATTER_PROVIDER_RUST=AVAILABLE' 'MATTER_PROVIDER_BAILEYS=RUST_NORMAL_DEFAULT' 'MATTER_PROVIDER_LIVE_STATUS=NOT_CHECKED'
      return 0 ;;
    --help)
      printf '%s\n' 'cargo run -- [--provider rust|baileys] [--check-only|--build-only|--pilot-build|--pilot-check|--pilot-resume-only|--pilot-pair-code|--provider-status|--provider-list|--help]' 'Default: baileys. Explicit --provider rust or MATTER_WA_PROVIDER=rust selects the legacy provider. Baileys --check-only checks/tests LuferOS Baileys-Rust; --build-only performs the verified revision-bound build without connecting; normal startup resumes the verified Baileys session. Explicit --pilot-build/--pilot-check/--pilot-pair-code/--pilot-resume-only use isolated code-only enrollment and read-only command tests.'
      return 0 ;;
    *) printf '%s\n' 'Accion desconocida; use --help' >&2; return 2 ;;
  esac
  case "$selected" in
    rust)
      if [[ "$action" == --pilot-* ]]; then
        printf '%s\n' 'Piloto disponible solo con --provider baileys' >&2
        return 2
      fi
      if [[ "$action" == run ]]; then
        launcher="$root/scripts/matter-supervised-run.sh"
        set --
      else
        launcher="$root/scripts/matter-verified-run.sh"
        set -- "$action"
      fi ;;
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
        # Verify exactly the same pinned, patched SDK used in Release.
        bash "$root/scripts/matter-baileys-sdk.sh"
        local sdk_config="$root/target/baileys-code-only/cargo-patch.toml"
        python3 "$root/scripts/matter-cargo-log.py" --config "$sdk_config" check --manifest-path "$manifest" --all-targets --features code-enrollment
        python3 "$root/scripts/matter-cargo-log.py" --config "$sdk_config" test --manifest-path "$manifest" --all-targets --features code-enrollment
        return
      fi
      bash "$root/scripts/matter-baileys-maintenance.sh" --run
      return ;;
  esac
  if [[ ! -f "$launcher" || -L "$launcher" ]]; then
    printf '%s\n' 'Lanzador verificado no disponible' >&2
    return 1
  fi
  printf 'MATTER_PROVIDER_SELECTED=%s\n' "$selected"
  MATTER_WA_PROVIDER="$selected" bash "$launcher" "$@"
}

main "$@"
