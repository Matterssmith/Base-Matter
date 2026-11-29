#!/usr/bin/env bash
# Selector local de proveedores. Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
set -Eeuo pipefail

main() {
  local root selected="${MATTER_WA_PROVIDER-rust}" action="run" launcher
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
    --check-only|--build-only) action="$1" ;;
    --provider-status|--provider-list)
      printf 'MATTER_PROVIDER_SELECTED=%s\n' "$selected"
      printf '%s\n' 'MATTER_PROVIDER_RUST=AVAILABLE' 'MATTER_PROVIDER_BAILEYS=ADAPTER_OFFLINE' 'MATTER_PROVIDER_LIVE_STATUS=NOT_CHECKED'
      return 0 ;;
    --help)
      printf '%s\n' 'cargo run -- [--provider rust|baileys] [--check-only|--build-only|--provider-status|--provider-list|--help]' 'Default: rust. Baileys --check-only runs offline adapter tests; live startup is disabled.'
      return 0 ;;
    *) printf '%s\n' 'Accion desconocida; use --help' >&2; return 2 ;;
  esac
  case "$selected" in
    rust)
      if [[ "$action" == run ]]; then
        launcher="$root/scripts/matter-supervised-run.sh"
        set --
      else
        launcher="$root/scripts/matter-verified-run.sh"
        set -- "$action"
      fi ;;
    baileys)
      if [[ "$action" == --check-only ]]; then
        if ! command -v node >/dev/null 2>&1; then
          printf '%s\n' 'Node.js 20+ requerido para las pruebas offline' >&2
          return 3
        fi
        printf '%s\n' 'MATTER_PROVIDER_SELECTED=baileys' 'MATTER_BAILEYS_CHECK=OFFLINE_ONLY'
        node --test "$root/providers/whatsapp-baileys/tests/adapter.test.mjs"
        return
      fi
      printf '%s\n' 'MATTER_PROVIDER_BAILEYS=LIVE_DISABLED; no se inicio ni se modifico ninguna sesion' >&2
      return 3 ;;
  esac
  if [[ ! -f "$launcher" || -L "$launcher" ]]; then
    printf '%s\n' 'Lanzador verificado no disponible' >&2
    return 1
  fi
  printf 'MATTER_PROVIDER_SELECTED=%s\n' "$selected"
  MATTER_WA_PROVIDER="$selected" bash "$launcher" "$@"
}

main "$@"
