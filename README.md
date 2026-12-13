# noir-lock

A small Wayland session locker with a blurred wallpaper, a large clock and one password field.

> **Status: alpha.** Locking, PAM unlock, the lock screen and the fade animations work. The `--watch` observer (lock before suspend) and `loginctl lock-session` support are not wired yet. Do not rely on it as your only lock until you have tested it on your own setup.

![noir-lock running: blurred wallpaper, large clock, date, avatar, name and a password field](docs/screenshot.png)

## Why

People who run a Wayland compositor with a custom shell often get their lock screen from that shell. When the shell crashes or restarts, the lock goes with it and the session is exposed. `swaylock` and `hyprlock` survive that. Both need layouts and widgets to configure, and neither matches a minimal, dark, Noir-style desktop. noir-lock runs as its own process and speaks the standard `ext-session-lock-v1` protocol. It shows only the clock, the date, your photo, your name and a password field.

It is built for the [Noir Desktop](https://github.com/noir-desktop) setup, and it works on any compositor that implements `ext-session-lock-v1`. It is tested on Umbriel and Niri.

## Features

- Covers every monitor, and keeps the session locked if the locker process dies.
- Unlocks only after PAM accepts the password. There is no other unlock path.
- Shows a blurred, dimmed wallpaper, a large clock, your avatar and your name.
- Fades in and out, and skips the animations when the desktop turns them off.
- Never fails to lock because of a bad config or a missing image.

## Install

Requires Rust 1.93+, GTK 4.10+, `gtk4-layer-shell` 1.3, the PAM development headers and `clang` (used by the PAM bindings). On Arch Linux:

```bash
sudo pacman -S --needed gtk4 gtk4-layer-shell pam clang
```

Build and install the binary, then install the PAM service. The service needs root, and the lock cannot unlock without it:

```bash
git clone https://github.com/noir-desktop/noir-lock
cd noir-lock
cargo install --path . --locked
sudo install -Dm644 packaging/pam.d/noir-lock /etc/pam.d/noir-lock
```

Before you rely on it, open a second TTY (`Ctrl+Alt+F3`) and log in there, so you can recover if something goes wrong. See [the manual PAM test](docs/pam-manual-test.md).

## Usage

```bash
noir-lock
```

The lock covers all monitors and focuses the password field. Type your password and press `Enter`.

| Flag | Effect |
| --- | --- |
| `--monitor CONNECTOR` | Show the password field on this output (for example `DP-1`). Other outputs show only the background. |
| `--notify-locked` | Print `locked` once the session is locked. |
| `--watch` | Not wired yet. Reserved for locking before suspend. |
| `-h`, `--help` | Show the help. |
| `-V`, `--version` | Show the version. |

Only one instance runs at a time. A second `noir-lock` exits silently while the first one is active.

Bind it to a key in your compositor. For example, with Niri:

```kdl
binds {
    Mod+L { spawn "noir-lock"; }
}
```

## Configuration

Every key is optional. Copy [`docs/config.example.toml`](docs/config.example.toml) to `~/.config/noir-lock/config.toml`.

| Key | Default | Effect |
| --- | --- | --- |
| `wallpaper` | none (solid dark background) | Image shown blurred and dimmed on every monitor. |
| `avatar` | `~/.face`, then a neutral icon | Photo shown in a 160 px circle. |
| `name` | system account name | Name shown under the photo. |

Paths starting with `~` expand to your home directory. A missing or invalid file, or an unreadable image, falls back to the defaults and never prevents the lock.

## Development

```bash
cargo test
cargo clippy --all-targets
cargo fmt --check
```

The manual runbooks for a real session are in [`docs/`](docs/).

## Security

- **Authentication:** the password goes only to PAM, through the `noir-lock` service, in a separate thread. The service uses `pam_unix` only, so there is no `faillock` lockout. The password is zeroed in memory after the attempt and is never logged or written to disk.
- **Fail closed:** a PAM error, a wrong password or an unreadable config never unlocks the session. If the process is killed, the compositor keeps the session locked (that is the `ext-session-lock-v1` contract). Recover from a TTY (`Ctrl+Alt+F3`), then log in and run `noir-lock` again or restart the compositor.
- **Boundaries:** it makes no network calls. It reads its config file, the images that file names and `~/.face`. The single-instance guard is a lock file in `$XDG_RUNTIME_DIR`. The `--watch` observer (in progress) talks to logind over the system D-Bus and starts another `noir-lock` process; nothing else spawns a command.
- **Root:** installing `/etc/pam.d/noir-lock` needs root. The binary runs as your user.
- **Limitation:** it is an alpha written by one person and has had no external audit.

To report a vulnerability, email the address on the maintainer's GitHub profile. Do not open a public issue with exploit details.

## Contributing

Issues and pull requests are welcome. Run `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` before opening a pull request.

## Acknowledgements

Built on [`gtk4-session-lock`](https://crates.io/crates/gtk4-session-lock), [`gtk4-layer-shell`](https://github.com/wmww/gtk4-layer-shell) and [`pam-client`](https://crates.io/crates/pam-client).

## License

MIT, Fernando Moreira. See [LICENSE](LICENSE).
