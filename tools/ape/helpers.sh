# helpers.sh
#
# Shared shell helpers for Cosmopolitan Actually Portable Executable (APE)
# builds.
#
# This file should be sourced.

# Return 0 if WSLInterop binfmt_misc handler is enabled, 1 otherwise.
is_wsl_interop() {
    [[ -r /proc/sys/fs/binfmt_misc/WSLInterop ]] \
        && grep -q '^enabled$' /proc/sys/fs/binfmt_misc/WSLInterop
}

# Return 0 if an APE binfmt_misc handler is registered and enabled, 1 otherwise.
ape_has_binfmt() {
    [[ -r /proc/sys/fs/binfmt_misc/APE ]] \
        && grep -q '^enabled$' /proc/sys/fs/binfmt_misc/APE
}

# Return 0 when APE executables must be invoked via the explicit ape-*.elf
# loader (e.g. under WSL with WSLInterop enabled and no APE binfmt_misc handler).
ape_needs_loader() {
    is_wsl_interop && ! ape_has_binfmt
}

# Detect the unpacked Cosmopolitan toolchain directory.
# Prints the directory path and returns 0 if valid, or prints nothing and returns 1.
ape_cosmo_dir() {
    local dir="${COSMO_DIR:-${HOME:-}/bin/jart.dev/cosmocc-5.1.0}"
    if [[ -d "${dir}" \
        && -x "${dir}/bin/apelink" \
        && -e "${dir}/bin/ape-x86_64.elf" \
        && -e "${dir}/bin/ape-aarch64.elf" \
        && -e "${dir}/bin/ape-m1.c" \
    ]]; then
        echo -n "${dir}"
        return 0
    fi
    return 1
}

# Detect the rustup nightly toolchain with the rust-src component installed.
# Prints the toolchain name and returns 0 if ready, or prints nothing and returns 1.
ape_rust_toolchain() {
    local toolchain="${APE_RUST_TOOLCHAIN:-nightly}"
    if ! command -v rustup >/dev/null 2>&1; then
        return 1
    fi
    local sysroot=""
    sysroot="$(rustup run "${toolchain}" rustc --print sysroot 2>/dev/null)" || return 1
    if [[ -n "${sysroot}" && -f "${sysroot}/lib/rustlib/src/rust/library/std/Cargo.toml" ]]; then
        echo -n "${toolchain}"
        return 0
    fi
    return 1
}

# Detect the host architecture's Cosmopolitan APE loader binary (ape-*.elf).
# Optional $1: Cosmopolitan toolchain directory (defaults to ape_cosmo_dir).
# Prints the executable path and returns 0 if found, or prints nothing and returns 1.
ape_loader_path() {
    local cosmo_dir="${1:-}"
    if [[ -z "${cosmo_dir}" ]]; then
        cosmo_dir="$(ape_cosmo_dir)" || return 1
    fi
    local host_arch=""
    host_arch="$(uname -m)"
    local loader=""
    case "${host_arch}" in
        x86_64)        loader="${cosmo_dir}/bin/ape-x86_64.elf" ;;
        aarch64|arm64) loader="${cosmo_dir}/bin/ape-aarch64.elf" ;;
        *)
            echo "ape_loader_path: unsupported host architecture '${host_arch}'" >&2
            return 1
            ;;
    esac
    if [[ -x "${loader}" ]]; then
        echo -n "${loader}"
        return 0
    fi
    return 1
}

# Execute an APE binary, prefixing with the host ape-*.elf loader when required.
ape_run() {
    local loader=""
    if ape_needs_loader; then
        loader="$(ape_loader_path "${COSMO_DIR:-}")" || loader=""
    fi
    if [[ -n "${loader}" ]]; then
        (set -euxo pipefail; "${loader}" "$@")
    else
        (set -euxo pipefail; "$@")
    fi
}
