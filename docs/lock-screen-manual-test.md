# Lock screen manual test

Run `./dev.sh lock` in the workspace root with `~/.config/noir-lock/config.toml`
pointing at a real photo (for example `~/Imagens/me.jpg`) and a real wallpaper.
Compare against `docs/noir-shell/design/paper/lock.png` in the workspace root.
Fill `Result` with `PASS` or `FAIL` and `Date` with the test day.

| # | Test | Result | Date |
| 1 | Clock and date match `lock.png` and stay legible over the wallpaper |  |  |
| 2 | Photo shows in a 160 px circle with the name below it |  |  |
| 3 | Wallpaper shows blurred and dimmed on every monitor |  |  |
| 4 | Second monitor shows only the wallpaper, no clock or field |  |  |
| 5 | Clock changes within one second of the minute turning over |  |  |
| 6 | Password field has keyboard focus as soon as the lock appears |  |  |
| 7 | Missing, invalid, and wallpaper-less configs still lock with defaults |  |  |
