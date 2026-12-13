# Backdrop blur manual test

The lock locks the real session, so keep a TTY at hand (`Ctrl+Alt+F3`) and run this from the
workspace root with `./dev.sh lock`. Set `wallpaper` in `~/.config/noir-lock/config.toml` to a
photo with fine detail, such as lines or text, and change `blur` as each row says. Fill `Result`
with `PASS` or `FAIL` and `Date` with the test day.

| # | Test | Result | Date |
| 1 | No `blur` key: the wallpaper is blurred and dimmed, as before | TODO | |
| 2 | `blur = true`: the same as row 1 | TODO | |
| 3 | `blur = false`: the wallpaper is sharp, with the dark layer still dimming it, and the clock stays legible | TODO | |
| 4 | `blur = false` with a 3440 px wide image: the image is not visibly soft on a 3440 px monitor | TODO | |
| 5 | `blur = "no"`: the lock keeps the blur and prints `warning: ignoring invalid lock config value for `blur`` on stderr | TODO | |
| 6 | `blur = false` with no `wallpaper`: the solid dark background, the same as without the key | TODO | |
