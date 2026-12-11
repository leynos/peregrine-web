#!/usr/bin/env bash
# Fast capability check for the repository's build standard.
#
# Runs before every build target so a missing tool produces an actionable
# installation hint rather than an opaque linker failure deep inside a Cargo
# invocation. Exits non-zero when a required component is absent, unusable, or
# does not match its pin.

set -euo pipefail

script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
# shellcheck source=scripts/build-tools-common.sh
. "$script_dir/build-tools-common.sh"

# Report on the executable Clang actually selects through the native wrapper.
# Hosts without the x86_64 GNU Linux target table keep their platform linker.
check_mold() {
  local pinned=$1 host=$2 host_status=$3
  [ "$host_status" -eq 0 ] || return 1
  if uses_mold "$host"; then
    verify_native_mold "$pinned" true
  else
    note "the pinned mold target is native x86_64 GNU Linux; using the platform linker on $(uname -sm)"
  fi
}

# Report on the toolchain half of the prerequisites: rustup itself and the
# pinned nightly. Any absence is fatal: the standard's parallel frontend is a
# nightly-only flag, and Cranelift is a pinned toolchain component.
check_toolchain() {
  local toolchain=$1 host=$2 host_status=$3 component_list=$4 component installed_name installed_components status=0
  if ! command -v rustup >/dev/null 2>&1; then
    note 'rustup not found on PATH; it is required to select the pinned nightly'
    note 'install it from https://rustup.rs'
    return 1
  fi
  [ "$host_status" -eq 0 ] || return 1
  if ! rustup toolchain list | awk -v expected="$toolchain-$host" \
    '$1 == expected { found = 1 } END { exit !found }'; then
    note "toolchain $toolchain is not installed"
    note 'install it with: make install-build-tools'
    return 1
  fi
  installed_components=$(rustup component list --toolchain "$toolchain" --installed) || {
    note "cannot inspect components for $toolchain; run make install-build-tools"
    return 1
  }
  while IFS= read -r component; do
    # rustup accepts the manifest's preview names but lists these installed
    # components without the suffix (llvm-tools and rustc-codegen-cranelift).
    installed_name=${component%-preview}
    # Target-independent components such as `rust-src` are listed bare, while
    # target-specific ones carry the host triple. Accept either form so a
    # pinned component is not reported missing when rustup installed it.
    if ! printf '%s\n' "$installed_components" | grep -Fxq "$installed_name-$host" &&
      ! printf '%s\n' "$installed_components" | grep -Fxq "$installed_name"; then
      note "missing $component for $toolchain; run make install-build-tools"
      status=1
    fi
  done <<< "$component_list"
  [ "$status" -eq 0 ] && note "toolchain $toolchain and selected components available"
  return "$status"
}

# Check the linker executables selected by the Cargo target and coverage flags.
check_linkers() {
  local coverage=$1 host=$2 host_status=$3 status=0 clang_command=${CLANG_COMMAND:-clang} lld_command=${LLD_COMMAND:-ld.lld}
  if [ "$host_status" -eq 0 ] && uses_mold "$host"; then
    if ! command -v "$clang_command" >/dev/null 2>&1; then
      note 'clang is missing for x86_64 GNU Linux; install the clang system package'
      status=1
    fi
  elif [ "$host_status" -ne 0 ]; then
    status=1
  fi
  if [ "$coverage" = true ]; then
    if ! command -v "$clang_command" >/dev/null 2>&1; then
      note 'clang is missing for coverage; install the clang system package'
      status=1
    fi
    if ! command -v "$lld_command" >/dev/null 2>&1; then
      note 'ld.lld is missing for coverage; install the lld system package'
      status=1
    fi
  fi
  return "$status"
}

# The development standard selects a native linker. Cargo's encoded flags take
# precedence over RUSTFLAGS, while an explicit cross target may select a
# different linker; neither route is part of this repository's supported matrix.
check_cargo_overrides() {
  local coverage=$1 host=$2 host_status=$3 target=${CARGO_BUILD_TARGET:-} mold_target=false
  [ "$host_status" -eq 0 ] || return 1
  if uses_mold "$host"; then mold_target=true; fi
  if [ "${CARGO_ENCODED_RUSTFLAGS+x}" = x ]; then
    note 'CARGO_ENCODED_RUSTFLAGS overrides the development flags; unset it before running Make gates'
    return 1
  fi
  if [ -n "$target" ] \
    && { [ "$mold_target" = false ] || [ "$target" != 'x86_64-unknown-linux-gnu' ]; }; then
    note "CARGO_BUILD_TARGET=$target is outside the supported native build; unset it before running Make gates"
    return 1
  fi
  if [ "$coverage" = false ] && [ "$mold_target" = true ] \
    && [ "${CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER+x}" = x ] \
    && [ "$CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER" != 'scripts/native-clang-linker.sh' ]; then
    note 'CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER bypasses the pinned Clang linker wrapper; unset it before development Make gates'
    return 1
  fi
}

# Run both checks unconditionally so a developer sees every missing piece in one
# pass rather than fixing them one failed run at a time.
main() {
  local status=0 mold_pin toolchain_pin component_list coverage=false host= host_status=0
  case ${1:-} in
    '') ;;
    --coverage) coverage=true ;;
    *) fail "unsupported check-build-tools option: $1" ;;
  esac
  # Resolve the pins into variables first. `fail` exits, but inside a command
  # substitution that exit kills only the subshell, so passing `$(mold_version)`
  # straight into a check would continue with an empty pin and report a
  # nonsensical drift. An assignment propagates the status, so this stops.
  mold_pin=$(mold_version) || return 1
  toolchain_pin=$(pinned_toolchain) || return 1
  component_list=$(pinned_components) || return 1
  if command -v rustup >/dev/null 2>&1; then
    host=$(default_host_triple) || {
      note 'cannot determine the rustup default host; check rustup show'
      host_status=1
      status=1
    }
  else
    host_status=1
  fi
  check_mold "$mold_pin" "$host" "$host_status" || status=1
  check_toolchain "$toolchain_pin" "$host" "$host_status" "$component_list" || status=1
  check_linkers "$coverage" "$host" "$host_status" || status=1
  check_cargo_overrides "$coverage" "$host" "$host_status" || status=1
  [ "$status" -eq 0 ] || note 'capability check failed; see the messages above'
  return "$status"
}

main "$@"
