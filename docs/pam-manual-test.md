# Manual PAM acceptance test

Run all five checks in a disposable nested Niri session first. Repeat them in
Umbriel with the session owner present and a recovery TTY available. The session
owner types their password directly into Noir Lock. Keep passwords out of logs,
screenshots, command lines and test records. Disable Wayland protocol tracing and
input recording before typing any real credentials.

## Prepare and rehearse recovery

Build with `cargo build`. The current binary requires GTK 4.10 or later,
`libgtk4-layer-shell` with session lock support, and Linux-PAM.

Check whether `/etc/pam.d/noir-lock` is already installed. If it exists, verify
its content with the administrator before testing and preserve the existing
configuration. To install the provided policy temporarily, run:

```sh
pkexec install -m 644 packaging/pam.d/noir-lock /etc/pam.d/noir-lock
```

In the outer Wayland session, create a disposable Niri runtime:

```sh
parent_display=${WAYLAND_DISPLAY:?Run inside a Wayland session}
case "$parent_display" in
    /*) ;;
    *) parent_display="${XDG_RUNTIME_DIR:?}/$parent_display" ;;
esac
test -S "$parent_display" || exit 1
runtime=$(mktemp -d)
printf 'binds {}\n' > "$runtime/niri.kdl"
env -u DISPLAY -u WAYLAND_SOCKET -u NIRI_SOCKET -u WAYLAND_DEBUG \
    XDG_RUNTIME_DIR="$runtime" WAYLAND_DISPLAY="$parent_display" \
    niri -c "$runtime/niri.kdl" &
nested_pid=$!
```

Wait for Niri to announce its socket. Run commands from the repository root in
the terminal that started Niri. Replace `wayland-1` below with the socket name
announced under the temporary runtime directory.

```sh
nested_display="$runtime/wayland-1"
test -S "$nested_display" || exit 1
env -u WAYLAND_SOCKET -u WAYLAND_DEBUG XDG_RUNTIME_DIR="$runtime" \
    WAYLAND_DISPLAY="$nested_display" GDK_BACKEND=wayland target/debug/noir-lock
```

Keep the outer terminal available. It can relaunch Noir Lock inside nested Niri
or stop the disposable compositor with `kill "$nested_pid"`.

For Umbriel, switch to a TTY with `Ctrl+Alt+F3` and verify that you can log in as
the session owner before testing. Record the Umbriel session's
`XDG_RUNTIME_DIR`, `WAYLAND_DISPLAY` and the absolute binary path from
`realpath target/debug/noir-lock`. Use these values to relaunch Noir Lock from
the TTY after restoring the PAM policy or terminating an unresponsive locker.
Return to the Umbriel session to authenticate in Noir Lock. Save open work
before the process-death test.

## Run the five checks

1. **Correct password.** Lock the session and enter the owner's password. Check
   that the desktop returns and the locker reports exit status `0`.
2. **Incorrect password.** Enter an incorrect test value. Check that the field
   is cleared, the message reads “Wrong password. Try again.” and the desktop
   stays hidden. Recover by entering the right password.
3. **Missing PAM service.** With the session unlocked, temporarily move the
   policy out of `/etc/pam.d/` from the recovery terminal. Lock again and enter
   an incorrect test value. Check that the message reads “Could not verify the
   password.” and the desktop stays hidden. Restore the policy from the recovery
   terminal before authenticating.
4. **Process death.** Start Noir Lock from a recovery terminal and record the
   PID. Submit an incorrect test value and send `kill -9 PID` while the field
   is disabled and the attempt is still running. Check that the compositor
   keeps the session locked. Relaunch Noir Lock and authenticate to recover.
5. **Appearance and input.** Compare the field with the approved idle,
   verifying, and error designs. Check the focus ring, masking, 360 × 44 px
   pill, disabled controls during verification and the visible error message.
   Submit using both Enter and the button. Verify the accessible names
   “Password” and “Unlock” and the error announcement with a screen reader.
   Capture the error after the field is cleared.

Record one result per compositor and check. Enter `PASS` or `FAIL` and the
test date in `YYYY-MM-DD` format. Attach the error-state screenshot without
any password or terminal output. After the test, restore the original PAM
configuration and stop the disposable compositor.

## Results

| Compositor | Test | Result | Date |
| --- | --- | --- | --- |
| niri | 1 | PASS | 2026-12-12 |
| niri | 2 | PASS | 2026-12-12 |
| niri | 3 | PASS | 2026-12-12 |
| niri | 4 | PASS | 2026-12-12 |
| niri | 5 | PASS | 2026-12-12 |
| umbriel | 1 | PASS | 2026-12-12 |
| umbriel | 2 | PASS | 2026-12-12 |
| umbriel | 3 | PASS | 2026-12-12 |
| umbriel | 4 | PASS | 2026-12-12 |
| umbriel | 5 | PASS | 2026-12-12 |

Verify the recorded acceptance results:

```sh
scripts/check-manual.sh docs/pam-manual-test.md
```
