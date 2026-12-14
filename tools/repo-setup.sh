#!/usr/bin/env bash
#
# miscellaneous tasks for setting up this repository

set -euo pipefail

cd "$(dirname "$0")/.."

# decompress the large AUL file.
# It's too large to commit to github.com so it is committed compressed.
# Annoyingly it must be manually decompressed after `git clone`.
FILE="./logs/programs/AppleUnifiedLogs/log-collect.logarchive/dsc/C208F2EB29B03D9EBA5645FD90E37B16"
FILE_XZ="${FILE}.xz"
if [[ ! -e "${FILE}" ]]; then
    (
        cd "$(dirname "$FILE_XZ")"
        set -x
        xz -kd "$(basename "$FILE_XZ")"
    )
fi

set -x
exec ./tools/log-files-time-update.sh
