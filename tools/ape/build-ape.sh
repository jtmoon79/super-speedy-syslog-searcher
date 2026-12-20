#!/usr/bin/env bash
#
# Build s4 as an Actually Portable Executable (APE) using Cosmopolitan Libc.
# References:
# * https://github.com/jart/cosmopolitan/releases/tag/5.1.0
# * https://jart.dev/ape.html
#
# Produces a fat x86_64+aarch64 APE binary by default at target/ape/s4.com.
#
# Environment variables:
#   COSMO_DIR           Path to unpacked cosmocc toolchain
#                       (default: $HOME/bin/jart.dev/cosmocc-5.1.0)
#   APE_RUST_TOOLCHAIN  rustup nightly toolchain to use (default: nightly)
#   CARGO_TARGET_DIR    Cargo target directory override (default: ./target)

set -euo pipefail

SCRIPT_DIR=$(CDPATH='' cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
REPO_ROOT=$(CDPATH='' cd -- "${SCRIPT_DIR}/../.." && pwd)
cd "${REPO_ROOT}"

# shellcheck source=tools/ape/helpers.sh
source "${SCRIPT_DIR}/helpers.sh"

SCRIPT_NAME=$(basename -- "$0")
readonly SCRIPT_NAME

ARCH_MODE="fat"
PROFILE="ape"
OUTPUT=""
SYNC_SPECS=1
CARGO_EXTRA_ARGS=()

usage() {
    cat >&2 <<EOF
Usage: ${SCRIPT_NAME} [OPTIONS] [-- CARGO_ARGS...]

Build s4 as a Cosmopolitan Actually Portable Executable (APE).

Options:
  --arch fat|x86_64|aarch64   Architectures to build (default: fat)
  --profile NAME              Cargo profile to use (default: ape)
  --output PATH               Output APE path (default: target/<profile>/s4.com)
  --no-sync-specs             Skip regenerating tools/ape/*-unknown-cosmo.json
  -h, --help                  Show this help message

Any remaining arguments (or arguments after --) are forwarded to cargo.

Environment:
  COSMO_DIR           Cosmopolitan toolchain dir (default: \$HOME/bin/jart.dev/cosmocc-5.1.0)
  APE_RUST_TOOLCHAIN  Nightly rustup toolchain (default: nightly)
EOF
}

while [[ $# -gt 0 ]]; do
    case "$1" in
        --arch)
            ARCH_MODE="$2"
            shift 2
            ;;
        --profile)
            PROFILE="$2"
            shift 2
            ;;
        --output)
            OUTPUT="$2"
            shift 2
            ;;
        --no-sync-specs)
            SYNC_SPECS=0
            shift
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        --)
            shift
            CARGO_EXTRA_ARGS+=("$@")
            break
            ;;
        *)
            CARGO_EXTRA_ARGS+=("$1")
            shift
            ;;
    esac
done

case "${ARCH_MODE}" in
    fat|x86_64|aarch64) ;;
    *)
        echo "${SCRIPT_NAME}: unsupported --arch '${ARCH_MODE}' (expected fat, x86_64, or aarch64)" >&2
        exit 1
        ;;
esac

if detected_cosmo_dir="$(ape_cosmo_dir)"; then
    export COSMO_DIR="${detected_cosmo_dir}"
else
    echo "${SCRIPT_NAME}: Cosmopolitan toolchain not found or incomplete at '${COSMO_DIR:-${HOME:-}/bin/jart.dev/cosmocc-5.1.0}' (set COSMO_DIR)" >&2
    exit 1
fi

if detected_toolchain="$(ape_rust_toolchain)"; then
    export APE_RUST_TOOLCHAIN="${detected_toolchain}"
else
    echo "${SCRIPT_NAME}: rustup toolchain '${APE_RUST_TOOLCHAIN:-nightly}' with 'rust-src' component is required." >&2
    echo "  Install with: rustup toolchain install ${APE_RUST_TOOLCHAIN:-nightly} --component rust-src" >&2
    exit 1
fi

BIN="${COSMO_DIR}/bin"
APELINK="${BIN}/apelink"
PECHECK="${BIN}/pecheck"

if [[ "${SYNC_SPECS}" -eq 1 ]]; then
    python3 "${SCRIPT_DIR}/gen-target-specs.py"
fi

# Resolve cosmo-compat's wrap.txt if already fetched in Cargo's registry cache.
# cosmo-ld.sh also falls back to scanning libcosmo_compat-*.rlib directly.
WRAP_TXT="$(
    cargo metadata --format-version 1 --all-features 2>/dev/null \
    | python3 -c '
import json, os, sys
try:
    meta = json.load(sys.stdin)
except Exception:
    sys.exit(0)
for pkg in meta.get("packages", []):
    if pkg.get("name") == "cosmo-compat":
        candidate = os.path.join(os.path.dirname(pkg["manifest_path"]), "wrap.txt")
        if os.path.isfile(candidate):
            print(candidate)
            break
' || true
)"
if [[ -n "${WRAP_TXT}" ]]; then
    export COSMO_WRAP_LIST="${WRAP_TXT}"
fi

TARGET_DIR="${CARGO_TARGET_DIR:-${REPO_ROOT}/target}"
PROFILE_DIR="${PROFILE}"
if [[ "${PROFILE}" = "dev" ]]; then
    PROFILE_DIR="debug"
fi

if [[ -z "${OUTPUT}" ]]; then
    OUTPUT="${TARGET_DIR}/${PROFILE_DIR}/s4.com"
fi
mkdir -p "$(dirname -- "${OUTPUT}")"

X86_64_BIN="${TARGET_DIR}/x86_64-unknown-cosmo/${PROFILE_DIR}/s4"
AARCH64_BIN="${TARGET_DIR}/aarch64-unknown-cosmo/${PROFILE_DIR}/s4"

if [[ "${ARCH_MODE}" = "fat" || "${ARCH_MODE}" = "x86_64" ]]; then
    echo "${SCRIPT_NAME}: building x86_64 APE ELF (profile=${PROFILE})..." >&2
    cargo +"${APE_RUST_TOOLCHAIN}" build-x86_64-ape --profile "${PROFILE}" "${CARGO_EXTRA_ARGS[@]}"
fi

if [[ "${ARCH_MODE}" = "fat" || "${ARCH_MODE}" = "aarch64" ]]; then
    echo "${SCRIPT_NAME}: building aarch64 APE ELF (profile=${PROFILE})..." >&2
    cargo +"${APE_RUST_TOOLCHAIN}" build-aarch64-ape --profile "${PROFILE}" "${CARGO_EXTRA_ARGS[@]}"
fi

echo "${SCRIPT_NAME}: linking APE '${OUTPUT}' (mode=${ARCH_MODE})..." >&2
case "${ARCH_MODE}" in
    fat)
        ape_run "${APELINK}" \
            -l "${BIN}/ape-x86_64.elf" \
            -l "${BIN}/ape-aarch64.elf" \
            -M "${BIN}/ape-m1.c" \
            -o "${OUTPUT}" \
            "${X86_64_BIN}" \
            "${AARCH64_BIN}"
        ;;
    x86_64)
        ape_run "${APELINK}" \
            -l "${BIN}/ape-x86_64.elf" \
            -o "${OUTPUT}" \
            "${X86_64_BIN}"
        ;;
    aarch64)
        ape_run "${APELINK}" \
            -l "${BIN}/ape-aarch64.elf" \
            -M "${BIN}/ape-m1.c" \
            -o "${OUTPUT}" \
            "${AARCH64_BIN}"
        ;;
esac

chmod +x "${OUTPUT}"

if [[ "${ARCH_MODE}" != "aarch64" && -x "${PECHECK}" ]]; then
    ape_run "${PECHECK}" "${OUTPUT}"
fi

SIZE_BYTES=$(wc -c < "${OUTPUT}")
echo "${SCRIPT_NAME}: built ${OUTPUT} (${SIZE_BYTES} bytes, arch=${ARCH_MODE})" >&2
if command -v file >/dev/null 2>&1; then
    (set -eux; file "${OUTPUT}") >&2
fi
