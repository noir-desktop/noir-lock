# Clean install manual test

Follow only the README on a machine without `noir-lock` installed. You need
root (the package installs `/etc/pam.d/noir-lock`) and a recovery TTY
available (`Ctrl+Alt+F3`) before you start. Fill `Result` with `PASS` or
`FAIL` and `Date` with the test day.

| # | Test | Result | Date |
| --- | --- | --- | --- |
| 1 | Build and install the package with only the README (`makepkg -si` in `packaging/arch`): `/usr/bin/noir-lock`, `/etc/pam.d/noir-lock` and the `noir-lock.service` user unit exist afterwards | PASS | 2026-12-12 |
| 2 | With the package installed, run `noir-lock`: the lock covers the screen and the correct password unlocks it | PASS | 2026-12-12 |
| 3 | With the package installed, run `systemctl --user enable --now noir-lock.service` and then `loginctl lock-session` in another terminal: the lock appears | PASS | 2026-12-12 |
| 4 | With the lock active, switch to a TTY (`Ctrl+Alt+F3`), log in and run `pkill -x noir-lock`: the session is recovered (a new `noir-lock` instance unlocks it) | PASS | 2026-12-12 |
| 5 | Uninstall the package: `/etc/pam.d/noir-lock` is gone, or kept as `.pacsave` when it was edited | PASS | 2026-12-12 |
| 6 | With the service active and the lock on screen, kill only the observer (`systemctl --user kill --kill-whom=main --signal=SIGKILL noir-lock.service`): the lock stays on screen and the service is back in about one second | PASS | 2026-12-12 |
| 7 | Open the repository settings on GitHub and check the Security tab: private vulnerability reporting is enabled | PASS | 2026-12-12 |

Verify the recorded acceptance results:

```sh
grep -c '| PASS | 2026-' docs/clean-install-manual-test.md
```

All seven rows must print `PASS` with a date before this plan closes.
