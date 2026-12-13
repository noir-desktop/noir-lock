# Lock triggers manual test

Run the observer in the foreground with `./dev.sh lock -- --watch` in the
workspace root (the binary only reaches `/usr/bin` with the package from
`packaging-and-pam`; the installed service is proven there). Fill `Result`
with `PASS` or `FAIL` and `Date` with the test day.

| # | Test | Result | Date |
| 1 | With the observer running, `loginctl lock-session` in another terminal shows the lock | PASS | 2026-12-12 |
| 2 | With the lock active, `loginctl lock-session` again keeps one lock instance (`pgrep -c -x noir-lock` shows the observer and one lock, 2 in total) and nothing changes on screen | PASS | 2026-12-12 |
| 3 | With the observer running, suspend (`systemctl suspend`) and wake: the lock is on screen on wake, without showing the session first | PASS | 2026-12-12 |
| 4 | With the lock active, stop the observer (`Ctrl+C` in its terminal, or `pkill -f 'noir-lock --watch'` from a TTY while locked): the lock stays on screen | PASS | 2026-12-12 |
