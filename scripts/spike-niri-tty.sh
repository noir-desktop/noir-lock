#!/usr/bin/env bash
# Run spike tests 2, 3 and 7 in a real Niri session started from a TTY.
set -euo pipefail

usage() {
    cat <<'USAGE'
Usage: spike-niri-tty.sh [--dry-run]

Start Niri on the current TTY with the real outputs, run spike tests 2, 3 and
7 against it, write the evidence to $HOME/noir-lock-spike-niri.log, and quit.
Run it from a TTY (Ctrl+Alt+F3), never from inside a Wayland session.
  --dry-run   Print the plan without starting Niri.
  -h, --help  Show this help.

Recovery if the screen stays locked: press Ctrl+Alt+F2 to return to the other
session, then run: kill "$(pidof niri)"
USAGE
}

repo=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
binary=$repo/target/debug/noir-lock
log=$HOME/noir-lock-spike-niri.log

if [[ ${1:-} == --inside ]]; then
    inside=true
else
    inside=false
    case ${1:-} in
        -h | --help) usage; exit 0 ;;
        --dry-run)
            printf 'Would start niri on this TTY and run tests 2, 3 and 7 (log: %s)\n' "$log"
            exit 0
            ;;
        '') ;;
        *) usage >&2; exit 2 ;;
    esac
fi

say() { printf '%s\n' "$*" | tee -a "$log"; }

run_inside() {
    : >"$log"
    # Safety net: quit Niri after 150 s even if a test hangs while locked.
    (sleep 150; niri msg action quit --skip-confirmation) &
    watchdog=$!
    trap 'kill "$watchdog" 2>/dev/null || true; niri msg action quit --skip-confirmation' EXIT

    sleep 3
    mapfile -t outputs < <(niri msg --json outputs | python3 -c \
        'import json,sys; print("\n".join(sorted(json.load(sys.stdin))))')
    say "outputs: ${outputs[*]}"
    if ((${#outputs[@]} < 2)); then
        say "FAIL: need at least two outputs"
        return 1
    fi
    first=${outputs[0]}
    second=${outputs[1]}

    # Test 2: every output gets a lock surface before locked().
    WAYLAND_DEBUG=client "$binary" --unlock-after 5 >/dev/null 2>"$log.t2" || say "test 2: exit $?"
    surfaces=$(grep -c 'get_lock_surface' "$log.t2" || true)
    say "test 2: lock surfaces=$surfaces outputs=${#outputs[@]} -> $([[ $surfaces -ge ${#outputs[@]} ]] && echo PASS || echo FAIL)"

    # Test 3: switching an output off and on during the lock gets a new lock surface.
    WAYLAND_DEBUG=client "$binary" --unlock-after 15 >/dev/null 2>"$log.t3" &
    pid=$!
    sleep 4
    before=$(grep -c 'get_lock_surface' "$log.t3" || true)
    niri msg output "$second" off
    sleep 2
    niri msg output "$second" on
    sleep 3
    after=$(grep -c 'get_lock_surface' "$log.t3" || true)
    wait "$pid" && status=0 || status=$?
    say "test 3: surfaces before=$before after=$after exit=$status -> $([[ $after -gt $before && $status -eq 0 ]] && echo PASS || echo FAIL)"

    # Test 7: a known connector runs without a warning; an unknown one warns and falls back.
    "$binary" --monitor "$second" --unlock-after 5 2>"$log.t7a" && status_a=0 || status_a=$?
    "$binary" --monitor NOPE-99 --unlock-after 5 2>"$log.t7b" && status_b=0 || status_b=$?
    warned=$(grep -c 'warning' "$log.t7b" || true)
    quiet=$(grep -c 'warning' "$log.t7a" || true)
    say "test 7: known exit=$status_a warnings=$quiet; unknown exit=$status_b warnings=$warned -> $([[ $status_a -eq 0 && $status_b -eq 0 && $quiet -eq 0 && $warned -ge 1 ]] && echo PASS || echo FAIL)"
    say "label check by eye: with --monitor $second the label should appear on $second only"
    say "done"
}

if $inside; then
    run_inside
    exit 0
fi

if [[ -n ${WAYLAND_DISPLAY:-} || -n ${DISPLAY:-} ]]; then
    printf 'error: run this from a TTY, not from inside a graphical session\n' >&2
    exit 2
fi
[[ -x $binary ]] || { printf 'error: build first: cargo build\n' >&2; exit 1; }

config=$(mktemp --suffix=.kdl)
trap 'rm -f "$config"' EXIT
cat >"$config" <<KDL
include "$HOME/.config/niri/monitor.kdl"
binds {}
spawn-at-startup "$repo/scripts/spike-niri-tty.sh" "--inside"
KDL
printf 'Starting Niri; results go to %s\n' "$log"
niri -c "$config"
printf '\n'
cat "$log"
