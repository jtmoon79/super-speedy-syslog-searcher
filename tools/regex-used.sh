#!/usr/bin/env bash
#
# Report datetime regex usage from the s4 summary for each file.
#
# Usage: PROGRAM=./target/release/s4 DIROUT=out ./tools/regex-used.sh <file-or-directory> [...]
# PROGRAM and DIROUT are optional.

set -euo pipefail

if [[ $# -eq 0 ]]; then
    echo "Usage: $0 <file-or-directory> [...]" >&2
    exit 2
fi

declare -a files=()
declare -a found=()
for path in "$@"; do
    if [[ -f "$path" ]]; then
        files+=("$path")
    elif [[ -d "$path" ]]; then
        prefix=''
        if [[ "$path" != /* ]]; then
            prefix=./
        fi
        mapfile -d '' -t found < <(find -H "$prefix$path" -xdev \( -type f -o -type l \) -print0)
        wait "$!" || {
            status=$?
            printf 'ERROR: could not list files under %q (exit %s)\n' "$path" "$status" >&2
            exit "$status"
        }
        for file in "${found[@]}"; do
            if [[ -f "$file" ]]; then
                files+=("${file#"$prefix"}")
            fi
        done
    else
        printf 'ERROR: expected an existing regular file or directory: %q\n' "$path" >&2
        exit 2
    fi
done

repo_root=$(CDPATH='' cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
readonly PROGRAM="${PROGRAM-${repo_root}/target/release/s4}"
declare -A counts=()
declare -a file_rows=()
declare -a count_rows=()

for file in "${files[@]}"; do
    input=$file
    if [[ "$input" == '-' ]]; then
        input=./-
    fi
    if summary=$("$PROGRAM" --summary --color=never -- "$input" 2>&1 >/dev/null); then
        ids=$(awk '
            /^[[:blank:]]*@\[[0-9]+\] regex #[0-9]+ \(count [0-9]+\), uses [0-9]+([[:blank:]]|$)/ {
                print substr($3, 2)
            }
        ' <<< "$summary" | sort -nu)
    else
        status=$?
        if [[ "$status" -eq 126 || "$status" -eq 127 ]]; then
            printf 'ERROR: could not run %q for %q (exit %s)\n' "$PROGRAM" "$file" "$status" >&2
            exit "$status"
        fi
        printf 'WARNING: skipping %q: %q failed (exit %s)\n' "$file" "$PROGRAM" "$status" >&2
        continue
    fi

    if [[ -z "$ids" ]]; then
        printf 'Ignoring %q: no datetime regex IDs in the s4 summary.\n' "$file" >&2
        continue
    fi

    file_ids=''
    while read -r id; do
        counts[$id]=$(( ${counts[$id]:-0} + 1 ))
        file_ids+="${file_ids:+, }#$id"
    done <<< "$ids"

    file_cell=${file//&/\&amp;}
    file_cell=${file_cell//</\&lt;}
    file_cell=${file_cell//>/\&gt;}
    file_cell=${file_cell//|/\&#124;}
    file_cell=${file_cell//$'\n'/\&#10;}
    file_rows+=("| $file_cell | $file_ids |")
done

if [[ ${#file_rows[@]} -gt 0 ]]; then
    sorted_ids=$(printf '%s\n' "${!counts[@]}" | sort -n)
    while read -r id; do
        count_rows+=("| #$id | ${counts[$id]} |")
    done <<< "$sorted_ids"
fi

count_table=$(printf '%s\n' '| regex | count |' '| --- | ---: |' "${count_rows[@]}" | column -t -s '|' -o '|')
file_table=$(printf '%s\n' '| file | regex |' '| --- | --- |' "${file_rows[@]}" | column -t -s '|' -o '|')
markdown="$count_table"$'\n\n'"$file_table"

bash "${repo_root}/tools/mdcat.sh" - <<< "$markdown"

if [[ -n "${DIROUT:-}" ]]; then
    mkdir -p -- "$DIROUT"
    report="${DIROUT}/regex-used.md"
    echo -E "$markdown" > "$report"
    "${repo_root}/tools/mdtohtml.sh" "$report" >&2
fi
