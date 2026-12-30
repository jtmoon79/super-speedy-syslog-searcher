#!/usr/bin/env bash
#
# run `mdcat` with preferred options
#
#     cargo install --locked mdcat
#

set -euo pipefail
    
cd "$(dirname -- "${0}")/.."

# in case `mdcat` is not in the PATH, add the default Cargo bin directory to the PATH
if ! command -v mdcat &>/dev/null; then
    export PATH="${PATH}:${HOME}/.cargo/bin"
    if ! command -v mdcat &>/dev/null; then
        echo "ERROR: mdcat is not installed." >&2
        echo "       cargo install --locked mdcat" >&2
        exit 1
    fi
fi

if [[ "${MDCAT_TRACE:-}" ]]; then
    set -x
fi
mdcat --full-width "${@}"
