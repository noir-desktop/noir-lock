#!/usr/bin/env bash
set -euo pipefail

usage() {
    cat <<'USAGE'
Usage: spike-nested.sh [--unlock-after SECONDS] [--monitor CONNECTOR] [--dry-run]

Run the built noir-lock binary in a disposable nested Niri.
  --unlock-after SECONDS   Unlock after this delay (default: 5).
  --monitor CONNECTOR      Select the output for the spike label.
  --dry-run                Print the plan without opening Niri.
  -h, --help               Show this help.

Example: cargo build && scripts/spike-nested.sh --monitor winit
USAGE
}

usage_error() {
    printf 'error: %s\n\n' "$1" >&2
    usage >&2
    exit 2
}

duration=5
monitor=
dry_run=false
while (($#)); do
    case $1 in
        --unlock-after|--monitor)
            flag=$1
            shift
            (($#)) || usage_error "missing value for $flag"
            value=$1
            ;;
        --unlock-after=*|--monitor=*)
            flag=${1%%=*}
            value=${1#*=}
            ;;
        --dry-run) dry_run=true; shift; continue ;;
        -h|--help) usage; exit 0 ;;
        *) usage_error "unknown option" ;;
    esac
    case $flag in
        --unlock-after)
            if [[ ! $value =~ ^[0-9]{1,10}$ ]] ||
                ((10#$value == 0 || 10#$value > 4294967295)); then
                usage_error "--unlock-after requires a positive number of seconds"
            fi
            duration=$value
            ;;
        --monitor)
            LC_ALL=C
            [[ $value =~ ^[[:graph:]]+$ && $value != -* ]] ||
                usage_error "--monitor requires a connector name"
            monitor=$value
            ;;
    esac
    shift
done

lock_args=(--unlock-after "$duration")
if [[ -n $monitor ]]; then
    lock_args+=(--monitor "$monitor")
fi
if "$dry_run"; then
    printf 'Run noir-lock in a disposable nested Niri with'
    printf ' %q' "${lock_args[@]}"
    printf '\n'
    exit 0
fi

binary=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)/target/debug/noir-lock
if [[ ! -x $binary ]] || ! command -v niri >/dev/null; then
    printf 'error: install Niri and run cargo build from the repository\n' >&2
    exit 1
fi

parent_display=${WAYLAND_DISPLAY:-}
if [[ -n $parent_display && $parent_display != /* ]]; then
    parent_display=${XDG_RUNTIME_DIR:-}/$parent_display
fi
if [[ ! -S $parent_display ]]; then
    printf 'error: a host Wayland display is required to nest Niri\n' >&2
    exit 1
fi

runtime=$(mktemp -d)
niri_pid=
trap '
    if [[ -n $niri_pid ]]; then
        kill "$niri_pid" 2>/dev/null || true
        wait "$niri_pid" 2>/dev/null || true
    fi
    rm -rf -- "$runtime"
' EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

printf 'binds {}\n' > "$runtime/niri.kdl"
printf 'Starting an isolated Niri session.\n' >&2
env -u DISPLAY -u WAYLAND_SOCKET -u NIRI_SOCKET -u WAYLAND_DEBUG \
    XDG_RUNTIME_DIR="$runtime" WAYLAND_DISPLAY="$parent_display" \
    niri -c "$runtime/niri.kdl" -- bash -c '
        runtime=$1
        binary=$2
        shift 2
        socket=${WAYLAND_DISPLAY:-}
        if [[ $socket != /* ]]; then
            socket=$runtime/$socket
        fi
        status=1
        if [[ $socket == "$runtime"/wayland-* && -S $socket ]]; then
            env -u WAYLAND_SOCKET GDK_BACKEND=wayland "$binary" "$@"
            status=$?
        else
            printf "error: Niri did not provide an isolated Wayland socket\n" >&2
        fi
        printf "%s\n" "$status" > "$runtime/status.tmp"
        mv -- "$runtime/status.tmp" "$runtime/status"
    ' bash "$runtime" "$binary" "${lock_args[@]}" &
niri_pid=$!

while [[ ! -s $runtime/status ]]; do
    if ! kill -0 "$niri_pid" 2>/dev/null; then
        printf 'error: nested Niri exited before noir-lock completed\n' >&2
        exit 1
    fi
    sleep 0.1
done
read -r status < "$runtime/status"
exit "$status"
