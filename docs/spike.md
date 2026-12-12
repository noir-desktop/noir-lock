# Session lock spike

Build the spike with `cargo build`. It requires Niri or Umbriel, GTK 4, and
`libgtk4-layer-shell` with session lock support. The binary stays locked until
the test timer expires or the compositor ends the session.

## Test environments

Run the timed smoke test in a disposable Niri window:

```sh
scripts/spike-nested.sh --unlock-after 5
```

For scenarios that need more than one invocation, start a disposable compositor
and keep it open between commands:

```sh
parent_display=${WAYLAND_DISPLAY:?Run inside a Wayland session}
case $parent_display in
    /*) ;;
    *) parent_display=${XDG_RUNTIME_DIR:?}/$parent_display ;;
esac
test -S "$parent_display" || exit 1
runtime=$(mktemp -d)
printf 'binds {}\n' > "$runtime/niri.kdl"
env -u DISPLAY -u WAYLAND_SOCKET -u NIRI_SOCKET \
    XDG_RUNTIME_DIR="$runtime" WAYLAND_DISPLAY="$parent_display" \
    niri -c "$runtime/niri.kdl" &
nested_pid=$!
printf 'Isolated runtime: %s\n' "$runtime"
```

Use this function from the same terminal to target the nested compositor. Wait
for Niri to print its Wayland socket before running it.

```sh
nested_lock() {
    local socket
    for socket in "$runtime"/wayland-*; do
        if [ -S "$socket" ]; then
            env -u WAYLAND_SOCKET XDG_RUNTIME_DIR="$runtime" \
                WAYLAND_DISPLAY="$socket" GDK_BACKEND=wayland \
                target/debug/noir-lock "$@"
            return $?
        fi
    done
    printf 'No nested Wayland socket found\n' >&2
    return 1
}
```

For background jobs that will receive a signal, launch the binary with `env`
directly so that `$!` identifies the binary, as in tests 4 and 6. After the
tests, stop the nested compositor with `kill "$nested_pid"` and remove its
temporary runtime directory.

On Umbriel, run with the session owner present and an accessible TTY
(`Ctrl+Alt+F3`). Record the session's `XDG_RUNTIME_DIR` and `WAYLAND_DISPLAY`
before testing, so the owner can relaunch the timed spike from the TTY.
Save any open work before attempting the process-death scenario. Use the
timed flag for every launch against the real desktop.

## Acceptance tests

1. **Lock and timed unlock.** Run `target/debug/noir-lock --unlock-after 5` on
   Umbriel or `nested_lock --unlock-after 5` on Niri. Verify that the normal
   desktop disappears, the spike appears, and the command exits with status 0
   after the desktop returns.
2. **Cover every output.** With at least two enabled outputs, run the timed
   command. Verify that each display is covered and exactly one displays the
   label. List connectors with `umbriel outputs` or `niri msg outputs` in the
   target session.
3. **Cover a new output.** Start the timed command with `--unlock-after 30`.
   Connect a second monitor after the lock appears. On Umbriel, a second
   terminal can also run `umbriel output-create spike-extra 1920x1080@60`.
   Verify that the new output is covered and the label stays on the original
   output. Remove the test output afterward with
   `umbriel output-destroy spike-extra`.
4. **Keep the session locked after process death.** Launch the binary against
   the isolated Niri socket with `--unlock-after 60`. For Umbriel, have the
   session owner run the equivalent timed command and keep the TTY available.

   ```sh
   # Use Niri's socket name from its startup output.
   socket="$runtime/wayland-1"
   test -S "$socket" || exit 1
   env -u WAYLAND_SOCKET XDG_RUNTIME_DIR="$runtime" WAYLAND_DISPLAY="$socket" \
       GDK_BACKEND=wayland target/debug/noir-lock --unlock-after 60 &
   pid=$!
   # Once the label appears, kill this specific instance.
   kill -9 "$pid"
   wait "$pid"
   ```

   Verify that the compositor still hides the normal desktop after the death.
   Proceed to test 5 before closing the compositor.
5. **Recover with a new instance.** In the same session run
   `target/debug/noir-lock --unlock-after 5` on Umbriel or
   `nested_lock --unlock-after 5` on Niri. Verify that the spike surface
   replaces the compositor's fallback and then returns control to the desktop.
   On Umbriel, use the recorded display environment from the TTY if needed.
6. **Refuse a second instance.** Start the same background command as test 4
   with the timed flag. Once the label appears, run the timed command a
   second time in the same runtime directory. Verify that the second process
   exits with status 0 immediately, the first process stays alive
   (`kill -0 "$pid"`), and the lock screen stays visible until its original
   timer expires.
7. **Select the configured output.** Run with
   `--monitor CONNECTOR --unlock-after 5`, using the second output's name.
   Verify that this output displays the label and the first displays a solid
   background. Repeat with an unknown connector to verify the warning and
   fallback to the first output.

The Niri 26.04 nested backend creates one output named `winit`. Use it for the
single-output scenarios and partial checks. Record the multi-output scenarios
as pending when only `winit` is available. They require a Niri session with
two actual outputs.

Record each result with its date and evidence in the decision record. Use
`scripts/check-adr.sh ADR_FILE` to check for all seven dated passes per
compositor.
