#!/usr/bin/env bash
#
# Link rustc-produced objects into a Cosmopolitan Libc ELF for one architecture.
#
# Invoked by rustc via tools/ape/cosmo-ld-x86_64.sh or
# tools/ape/cosmo-ld-aarch64.sh
# (which set COSMO_LD_ARCH).
#
# Environment variables:
#   COSMO_DIR       Path to unpacked cosmocc toolchain
#                   (default: $HOME/bin/jart.dev/cosmocc-5.1.0)
#   COSMO_LD_ARCH   Target architecture: x86_64 or aarch64
#   COSMO_WRAP_LIST Optional path to cosmo-compat's wrap.txt
#                   (auto-discovered from libcosmo_compat-*.rlib if unset)
#   COSMO_LD_DEBUG  Optional file path to log the filtered linker args

set -euo pipefail

SCRIPT_DIR="$(CDPATH='' cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(CDPATH='' cd -- "${SCRIPT_DIR}/../.." && pwd)"

# shellcheck source=tools/ape/helpers.sh
source "${SCRIPT_DIR}/helpers.sh"

ARCH="${COSMO_LD_ARCH:-}"
if [[ -z "${ARCH}" ]]; then
    echo "cosmo-ld: COSMO_LD_ARCH must be set (x86_64 or aarch64)" >&2
    exit 1
fi

if detected_cosmo_dir="$(ape_cosmo_dir)"; then
    COSMO_DIR="${detected_cosmo_dir}"
else
    echo "cosmo-ld: Cosmopolitan toolchain not found; you can override with COSMO_DIR" >&2
    exit 1
fi

BIN="${COSMO_DIR}/bin"
LIB="${COSMO_DIR}/${ARCH}-linux-cosmo/lib"
LD="${BIN}/${ARCH}-linux-cosmo-ld"
AS="${BIN}/${ARCH}-linux-cosmo-as"
NM="${BIN}/${ARCH}-linux-cosmo-nm"
AR="${BIN}/${ARCH}-linux-cosmo-ar"
OBJCOPY="${BIN}/${ARCH}-linux-cosmo-objcopy"
FIXUPOBJ="${BIN}/fixupobj"

if [[ ! -x "${LD}" ]]; then
    echo "cosmo-ld: Cosmopolitan linker not found at '${LD}'; you can override with COSMO_DIR" >&2
    exit 1
fi

COMMON_FLAGS=(
    -z noexecstack
    -z norelro
    --gc-sections
    "-L${LIB}"
)

case "${ARCH}" in
    x86_64)
        CRT=("${LIB}/ape.o" "${LIB}/crt.o")
        ARCH_FLAGS=(
            -m elf_x86_64
            -static
            -T "${LIB}/ape.lds"
            -z common-page-size=4096
            -z max-page-size=16384
        )
        ;;
    aarch64)
        # aarch64 half is a plain Cosmopolitan ELF embedded by apelink.
        CRT=("${LIB}/crt.o")
        ARCH_FLAGS=(
            -Bstatic
            -X
            -EL
            -maarch64linux
            -T "${LIB}/aarch64.lds"
            -z common-page-size=16384
            -z max-page-size=16384
        )
        ;;
    *)
        echo "cosmo-ld: unsupported arch '${ARCH}'" >&2
        exit 1
        ;;
esac

OUTPUT=""
ARGS=()
COMPAT_RLIB=""

# Translate rustc's gnu-cc linker command line into direct GNU ld arguments.
# Calling ld directly avoids gcc -> collect2 nested APE execution, which works
# cleanly under WSL even when WSLInterop is active.
append_ld_flag() {
    local flag="$1"
    case "${flag}" in
        -pie|--pic-executable|-Bdynamic)
            return 0
            ;;
        *)
            ARGS+=("${flag}")
            ;;
    esac
}

while [[ $# -gt 0 ]]; do
    arg="$1"
    case "${arg}" in
        -o)
            OUTPUT="$2"
            shift
            ;;
        -o*)
            OUTPUT="${arg#-o}"
            ;;
        # GCC driver flags handled by ARCH_FLAGS / COMMON_FLAGS.
        -m64|-static|-no-pie|-fno-pie|-pie|-static-pie|-fuse-ld=*|-shared|-rdynamic|-nodefaultlibs|-nostartfiles|-nostdlib)
            ;;
        # libcosmo.a provides libc, libm, pthreads, dl, and compiler-rt/libunwind.
        -lc|-lm|-ldl|-lrt|-lutil|-lpthread|-lgcc|-lgcc_s|-lunwind)
            ;;
        # Unpack -Wl,a,b,... into individual ld flags while dropping relro/now/defs/pie/Bdynamic.
        -Wl,*)
            IFS=',' read -r -a wl_parts <<< "${arg#-Wl,}"
            idx=0
            while [[ "${idx}" -lt ${#wl_parts[@]} ]]; do
                part="${wl_parts[$idx]}"
                if [[ "${part}" = "-z" && $((idx + 1)) -lt ${#wl_parts[@]} ]]; then
                    next="${wl_parts[$((idx + 1))]}"
                    case "${next}" in
                        relro|norelro|now|defs)
                            idx=$((idx + 2))
                            continue
                            ;;
                    esac
                fi
                case "${part}" in
                    -zrelro|-znow|-zdefs)
                        ;;
                    *)
                        append_ld_flag "${part}"
                        ;;
                esac
                idx=$((idx + 1))
            done
            ;;
        -L)
            ARGS+=("-L" "$2")
            shift
            ;;
        */libcosmo_compat-*.rlib)
            COMPAT_RLIB="${arg}"
            ARGS+=("${arg}")
            ;;
        *)
            ARGS+=("${arg}")
            ;;
    esac
    shift
done

if [[ -z "${OUTPUT}" ]]; then
    echo "cosmo-ld: missing -o output argument in link command" >&2
    exit 1
fi

# Collect libc symbols wrapped by cosmo-compat.
WRAP_SYMS=()
if [[ -n "${COSMO_WRAP_LIST:-}" && -f "${COSMO_WRAP_LIST}" ]]; then
    while IFS= read -r sym; do
        [[ -n "${sym}" && "${sym}" != \#* ]] && WRAP_SYMS+=("${sym}")
    done < "${COSMO_WRAP_LIST}"
elif [[ -n "${COMPAT_RLIB}" ]]; then
    while IFS= read -r sym; do
        [[ -n "${sym}" ]] && WRAP_SYMS+=("${sym}")
    done < <(
        ape_run "${NM}" -g --defined-only "${COMPAT_RLIB}" 2>/dev/null \
        | awk '$2 == "T" && $3 ~ /^__wrap_/ { sub(/^__wrap_/, "", $3); print $3 }' \
        | LC_ALL=C sort -u
    )
fi

WRAPS=()
for sym in "${WRAP_SYMS[@]}"; do
    WRAPS+=("--wrap=${sym}")
done

if [[ -n "${COSMO_LD_DEBUG:-}" ]]; then
    printf '%s\n' "${ARGS[@]}" >> "${COSMO_LD_DEBUG}"
fi

# Cache symbol-redefined libcosmo.a under target/ape/cache/<arch>/ so we never
# write into COSMO_DIR. Renaming wrapped symbols to __cosmo_real_<sym> keeps
# Cosmopolitan's own internal calls from bouncing back into Rust's translators.
TARGET_DIR="${CARGO_TARGET_DIR:-${REPO_ROOT}/target}"
CACHE_DIR="${TARGET_DIR}/ape/cache/${ARCH}"
LIBCOSMO="${LIB}/libcosmo.a"

if [[ ${#WRAP_SYMS[@]} -gt 0 ]]; then
    mkdir -p "${CACHE_DIR}"
    SUM="$(printf '%s\n' "${WRAP_SYMS[@]}" | cksum | awk '{print $1}')"
    UNWRAPPED_LIBCOSMO="${CACHE_DIR}/libcosmo-unwrapped-${SUM}.a"
    if [[ ! -f "${UNWRAPPED_LIBCOSMO}" || "${LIB}/libcosmo.a" -nt "${UNWRAPPED_LIBCOSMO}" ]]; then
        TMP="${UNWRAPPED_LIBCOSMO}.$$"
        for sym in "${WRAP_SYMS[@]}"; do
            printf '%s __cosmo_real_%s\n' "${sym}" "${sym}"
        done > "${TMP}.syms"
        ape_run "${OBJCOPY}" --redefine-syms="${TMP}.syms" "${LIB}/libcosmo.a" "${TMP}"
        rm -f "${TMP}.syms"
        mv -f "${TMP}" "${UNWRAPPED_LIBCOSMO}"
    fi
    LIBCOSMO="${UNWRAPPED_LIBCOSMO}"

    # Any rlib containing native C objects (not *.rcgu.o) speaks host-native
    # Cosmopolitan ABI, so redirect its wrapped calls to __cosmo_real_*.
    for i in "${!ARGS[@]}"; do
        arg="${ARGS[$i]}"
        case "${arg}" in
            *.rlib) ;;
            *) continue ;;
        esac
        if ! ape_run "${AR}" t "${arg}" 2>/dev/null \
            | sed 's/[[:space:]]*$//' \
            | grep -E '\.o$' \
            | grep -qv '\.rcgu\.o$'; then
            continue
        fi
        NATIVE_OUT="${arg}.cosmo-native-${SUM}.a"
        if [[ ! -f "${NATIVE_OUT}" || "${arg}" -nt "${NATIVE_OUT}" ]]; then
            TMP="${NATIVE_OUT}.$$"
            for sym in "${WRAP_SYMS[@]}"; do
                printf '%s __cosmo_real_%s\n' "${sym}" "${sym}"
            done > "${TMP}.syms"
            ape_run "${OBJCOPY}" --redefine-syms="${TMP}.syms" "${arg}" "${TMP}"
            rm -f "${TMP}.syms"
            mv -f "${TMP}" "${NATIVE_OUT}"
        fi
        ARGS[i]="${NATIVE_OUT}"
    done
fi

# Bridge Cosmopolitan 5.x compile-time constant macros (e.g. errno, O_*, SIG*,
# F_*, PROT_*, RLIMIT_*) for cosmo-compat v10, which expects load-time globals.
CONSTS_ARGS=()
if [[ -n "${COMPAT_RLIB}" ]]; then
    mkdir -p "${CACHE_DIR}"
    CONSTS_GEN="${SCRIPT_DIR}/gen-cosmo-consts.py"
    CONSTS_KEY="$(printf '%s\n%s\n' "${LIB}/libcosmo.a" "$(basename "${COMPAT_RLIB}")" | cksum | awk '{print $1}')"
    CONSTS_OBJ="${CACHE_DIR}/cosmo-consts-${CONSTS_KEY}.o"
    CONSTS_DEF="${CACHE_DIR}/cosmo-consts-${CONSTS_KEY}.defsyms"
    if [[ ! -f "${CONSTS_OBJ}" || ! -f "${CONSTS_DEF}" \
        || "${LIB}/libcosmo.a" -nt "${CONSTS_OBJ}" \
        || "${COMPAT_RLIB}" -nt "${CONSTS_OBJ}" \
        || "${CONSTS_GEN}" -nt "${CONSTS_OBJ}" ]]; then
        TMP_ASM="${CONSTS_OBJ}.$$.s"
        TMP_OBJ="${CONSTS_OBJ}.$$.o"
        TMP_DEF="${CONSTS_DEF}.$$"
        LOADER_ARG=""
        if ape_needs_loader; then
            LOADER_ARG="$(ape_loader_path "${COSMO_DIR}")" || LOADER_ARG=""
        fi
        python3 "${CONSTS_GEN}" \
            --cosmo-dir "${COSMO_DIR}" \
            --nm "${NM}" \
            --ape-loader "${LOADER_ARG}" \
            --libcosmo "${LIB}/libcosmo.a" \
            --compat-rlib "${COMPAT_RLIB}" \
            --out-asm "${TMP_ASM}" \
            --out-defsyms "${TMP_DEF}"
        ape_run "${AS}" -o "${TMP_OBJ}" "${TMP_ASM}"
        rm -f "${TMP_ASM}"
        mv -f "${TMP_OBJ}" "${CONSTS_OBJ}"
        mv -f "${TMP_DEF}" "${CONSTS_DEF}"
    fi
    CONSTS_ARGS+=("${CONSTS_OBJ}")
    while IFS= read -r spec; do
        if [[ -n "${spec}" ]]; then
            target="${spec#*=}"
            CONSTS_ARGS+=("-u" "${target}" "--defsym" "${spec}")
        fi
    done < "${CONSTS_DEF}"
fi

ape_run "${LD}" -o "${OUTPUT}" "${ARCH_FLAGS[@]}" "${COMMON_FLAGS[@]}" "${WRAPS[@]}" "${CRT[@]}" "${ARGS[@]}" "${CONSTS_ARGS[@]}" "${LIBCOSMO}"

# Rewrite the linked ELF into the layout expected by apelink and the APE loader.
ape_run "${FIXUPOBJ}" "${OUTPUT}"
