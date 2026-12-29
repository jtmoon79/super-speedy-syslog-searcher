#!/usr/bin/env bash
#
# Update the filesystem modification datetime for files under `./logs/`.
# Uses listing of files + datetime in `log-files-time-update.txt`.
# Check correctness of files listing after processing.
#
# Setting the filesystem datetime of repository syslog files is more realisitic
# for testing. Syslog processing may require using the file's
# filesystem modified datetime.
#
# A helpful command for reviewing datetimes in files
#     find -type f \
#         -not \( -name '*.gz' -or -name '*xz' -or -name '*.tar' -or -name 'wtmp' -or -name 'btmp' -or -name '*json' -or -name '*xml' -or -name '*.zip' -or -name 'faillog' -or -name 'lastlog' \) \
#         -printf '%p|%AF %AH:%AM:%AS\n' -exec tail -n2 {} \; -exec echo \;
#
# `SKIP_TAIL=1` can be set to skip printing contents of files not listed.

set -euo pipefail

cd "$(dirname -- "${0}")/.."
times_listing=$(readlink -f "./tools/log-files-time-update.txt")

declare -a files_listed=()
declare -a files_nodate=()
declare -a files_noexist=()
declare -A files_touchfailed=()

PYTHON=${PYTHON-python3}

tmpt=$(mktemp -p /tmp tmp_XXXXXX)

# does `touch` support typical datetime format from `log-files-time-update.txt`?
# `touch` on MacOS does not support timezone as numeric offset, see https://ss64.com/mac/touch.html
touch_support=false
if touch -c -d '2023-12-15T14:34:48-0800' "${tmpt}" &>/dev/null; then
    touch_support=true
else
    if ! which "${PYTHON}" &>/dev/null; then
        echo "touch does not support the required datetime format and fallback ${PYTHON} not found" >&2
        rm "${tmpt}"
        exit 1
    fi
fi

# does `stat` support format `%y` for modification time?
# `stat` on MacOS does not, see https://ss64.com/mac/stat.html
stat_support_y=false
if stat --format='%y' -- "${tmpt}" &>/dev/null; then
    stat_support_y=true
fi

rm "${tmpt}"

chmod +x ./tools/setup-repo.sh || true
./tools/setup-repo.sh

#
# for each file in listing, set the filesystem datetime attributes using `touch`
#

while read -r file_date; do
    # ignore empty lines
    if [[ -z "${file_date}" ]]; then
        continue
    fi
    file=$(echo -n "${file_date}" | cut -f 1 -d '|')
    # ignore lines starting with '#'
    if [[ "${file:0:1}" = '#' ]]; then
        continue
    fi
    # remember this file from the listing
    files_listed[${#files_listed[@]}]=${file}
    if [[ ! -e "${file}" ]]; then
        files_noexist[${#files_noexist[@]}]=${file}
        continue
    fi
    date=$(echo -n "${file_date}" | cut -f 2 -d '|')
    # empty date field!
    if [[ -z "${date}" ]]; then
        files_nodate[${#files_nodate[@]}]=${file}
        continue
    fi
    (
        if ${touch_support}; then
            set -x
            touch --no-create --date="${date}" "${file}"
        else
            set -x
            "${PYTHON}" -c "\
import os, sys, datetime; \
arg1 = sys.argv[1]; \
arg2 = sys.argv[2]; \
ts = datetime.datetime.fromisoformat(arg2).timestamp(); \
os.utime(arg1, (ts, ts))" "${file}" "${date}"
        fi
    ) || {
        files_touchfailed[${file}]=${date}
        continue
    }
done <<< $(cat "${times_listing}")

#
# let developer know about potential problems
#

# touch failed?
if [[ "${#files_touchfailed[@]}" -gt 0 ]]; then
    echo -e "\nFiles touch failed listed in '${times_listing}'\n" >&2
    ret=1
fi
for file in "${!files_touchfailed[@]}"; do
    date=${files_touchfailed["${file}"]}
    echo -e "\e[1m\e[93mdate: '${date}', file: '${file}'\e[0m" >&2
    echo
done

declare -i ret=0

# file in listing did not exist?
if [[ "${#files_noexist[@]}" -gt 0 ]]; then
    echo -e "\nFiles do not exist listed in '${times_listing}'\n" >&2
    ret=1
fi
for file in "${files_noexist[@]}"; do
    echo -e "\e[1m\e[93m${file}\e[0m" >&2
    echo
done

# file in listing did not have a date?
if [[ "${#files_nodate[@]}" -gt 0 ]]; then
    echo -e "\nFiles without a datetime listed in '${times_listing}'\n" >&2
    ret=1
fi
for file in "${files_nodate[@]}"; do
    echo -e "\e[1m\e[31m'${file}'\e[0m" >&2
    echo
done

# are actual files found on the filesystem also listed in the listing?
# XXX: O(n^2)
banner=false
declare -a files_not_listed=()
while read -r file_actual; do
    found=false
    for file_listed in "${files_listed[@]}"; do
        if [[ "${file_actual}" = "${file_listed}" ]]; then
            found=true
            break
        fi
    done
    if ${found}; then
        continue
    fi
    files_not_listed+=("${file_actual}")
    if ! ${banner}; then
        echo -e "Files found on filesystem but not found in listing '${times_listing}'\n" >&2
        banner=true
    fi
    if ${stat_support_y}; then
        file_time=$(stat --format='%y' -- "${file_actual}")
    else
        file_time=$(stat -f '%m' "${file_actual}")
    fi
    echo -e "\e[1m\e[93m${file_actual}|${file_time}\e[0m" >&2
done <<< $(find ./logs/ -type f | sort)

if [[ "${#files_not_listed[@]}" -gt 0 ]] && ! [[ "${SKIP_TAIL+x}" ]]; then
    echo -e "\nFiles found on filesystem but not found in listing '${times_listing}'\n" >&2
    for file in "${files_not_listed[@]}"; do
        echo -e "\e[1m\e[93m${file}\e[0m" >&2
        tail -n2 "${file}" | sed 's/^/\t/' >&2
        echo >&2
        echo
    done
fi

exit ${ret}
