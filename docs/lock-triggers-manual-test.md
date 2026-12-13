# Lock triggers manual test

Run the observer in the foreground with `./dev.sh lock -- --watch` in the
workspace root (the binary only reaches `/usr/bin` with the package from
`packaging-and-pam`; the installed service is proven there). Fill `Result`
with `PASS` or `FAIL` and `Date` with the test day.

| # | Test | Result | Date |
| 1 | With the observer running, `loginctl lock-session` in another terminal shows the lock | | |
| 2 | With the lock active, `loginctl lock-session` again keeps one lock instance (`pgrep -c -f 'noir-lock$'` shows the observer and one lock, 2 in total) and nothing changes on screen | | |
| 3 | With the observer running, suspend (`systemctl suspend`) and wake: the lock is on screen on wake, without showing the session first | | |
| 4 | With the lock active, stop the observer with `Ctrl+C`: the lock stays on screen | | |
