#!/usr/bin/env bash
set -euo pipefail

usage() {
    printf 'Usage: %s ADR_FILE\n\nRequire one dated PASS per spike test and compositor.\n' "${0##*/}"
}

if [[ $# == 1 && ( $1 == --help || $1 == -h ) ]]; then
    usage
    exit 0
fi
if [[ $# != 1 || $1 == -* ]]; then
    usage >&2
    exit 2
fi
if [[ ! -f $1 || ! -r $1 ]]; then
    printf 'error: cannot read the ADR (%s)\n' "$1" >&2
    exit 1
fi

awk -F '|' '
    function trim(value) {
        gsub(/^[[:space:]]+|[[:space:]]+$/, "", value)
        return value
    }
    $1 == "" {
        compositor = trim($2)
        test = trim($3)
        status = trim($4)
        date = trim($5)
        if ((compositor == "niri" || compositor == "umbriel") && test ~ /^[1-7]$/) {
            rows[compositor, test]++
            if (status == "PASS" && date ~ /^[0-9]{4}-[0-9]{2}-[0-9]{2}$/) {
                passes[compositor, test]++
            }
        }
    }
    END {
        split("niri umbriel", compositors, " ")
        for (index_ in compositors) {
            compositor = compositors[index_]
            for (test = 1; test <= 7; test++) {
                if (rows[compositor, test] != 1 || passes[compositor, test] != 1) {
                    printf "error: %s test %d requires exactly one dated PASS row\n", compositor, test > "/dev/stderr"
                    failed = 1
                }
            }
        }
        exit failed
    }
' < "$1"
