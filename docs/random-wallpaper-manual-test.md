# Random wallpaper manual test

The lock locks the real session, so keep a TTY at hand (`Ctrl+Alt+F3`) and run this from the
workspace root with `./dev.sh lock`. Point `wallpaper` in `~/.config/noir-lock/config.toml` at the
path each row names. Fill `Result` with `PASS` or `FAIL` and `Date` with the test day.

Make a folder with three clearly different images, for example `~/Pictures/lock-test/a.png`,
`b.jpg` and `c.webp`, plus a text file named `notes.txt` in the same folder.

| # | Test | Result | Date |
| 1 | `wallpaper = "~/Pictures/lock-test"`: after six lock and unlock rounds, at least two different images appeared | TODO | |
| 2 | The same folder never shows `notes.txt`, and no round fails to lock | TODO | |
| 3 | An empty folder locks with the solid dark background and prints `warning: ignoring lock wallpaper; no readable image found; using the default` on stderr | TODO | |
| 4 | `wallpaper = "~/Pictures/lock-test/a.png"` (a file) shows that image every round, as before | TODO | |
| 5 | A path that does not exist locks with the solid dark background and the same warning | TODO | |
| 6 | A folder that holds only a file named `broken.png` with text inside locks with the solid dark background and the same warning | TODO | |
