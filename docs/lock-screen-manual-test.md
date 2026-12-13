# Lock screen manual test

Run `./dev.sh lock` in the workspace root with `~/.config/noir-lock/config.toml`
pointing at a real photo (for example `~/Imagens/me.jpg`) and a real wallpaper.
Compare against `docs/noir-shell/design/paper/lock.png` in the workspace root.
Fill `Result` with `PASS` or `FAIL` and `Date` with the test day.

| # | Test | Result | Date |
| 1 | Clock and date match `lock.png` and stay legible over the wallpaper | PASS | 2026-12-12 |
| 2 | Photo shows in a 160 px circle with the name below it | PASS | 2026-12-12 |
| 3 | Wallpaper shows blurred and dimmed on every monitor | PASS | 2026-12-12 |
| 4 | Second monitor shows only the wallpaper, no clock or field | PASS | 2026-12-12 |
| 5 | Clock changes within one second of the minute turning over | PASS | 2026-12-12 |
| 6 | Password field has keyboard focus as soon as the lock appears | PASS | 2026-12-12 |
| 7 | Missing, invalid, and wallpaper-less configs still lock with defaults | PASS | 2026-12-12 |
| 8 | `--monitor DP-1` with `monitor = "HDMI-A-1"` in the config shows the field on `DP-1` | PASS | 2026-12-13 |
| 9 | No flag with `monitor = "HDMI-A-1"` in the config shows the field on the configured monitor | PASS | 2026-12-13 |
| 10 | With `--watch` active, `loginctl lock-session` shows the field on the configured monitor | PASS | 2026-12-13 |
