# Lock animations manual test

Run `./dev.sh lock` in the workspace root on Umbriel with animations enabled.
Check the entry fade, then type the correct password and check the exit fade.
Repeat with animations disabled for the reduced-motion case.
Fill `Result` with `PASS` or `FAIL` and `Date` with the test day.

To disable animations, run:

```sh
gsettings set org.gnome.desktop.interface enable-animations false
```

If GTK on Umbriel does not react to that key, set instead in
`~/.config/gtk-4.0/settings.ini`:

```ini
[Settings]
gtk-enable-animations=false
```

and note the method used in row 3. Restore afterwards:

```sh
gsettings reset org.gnome.desktop.interface enable-animations
```

(or remove the `settings.ini` line).

| # | Test | Result | Date |
| 1 | Lock appears with backdrop and content fading in over about 300 ms | PASS | 2026-12-12 |
| 2 | Correct password fades the screen out over about 200 ms before the session returns; wrong password shows no exit fade | PASS | 2026-12-12 |
| 3 | With animations disabled the screen appears and disappears at once, and password behavior is unchanged | PASS | 2026-12-12 |
| 4 | Wrong password shows the error with no exit fade and the session stays locked | PASS | 2026-12-12 |
