#!/usr/bin/env bash
set -euo pipefail
export COSMO_LD_ARCH="aarch64"
exec "$(CDPATH='' cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)/cosmo-ld.sh" "$@"
