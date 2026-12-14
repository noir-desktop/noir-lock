# noir-lock

A fast, secure Wayland session locker written in Rust, built on `ext-session-lock-v1` and PAM.

> **Status: alpha.** Locking, PAM unlock, the lock screen, the fade animations and the `--watch` observer (lock on `loginctl lock-session` and before suspend) work. Do not rely on it as your only lock until you have tested it on your own setup.

![noir-lock running: a dimmed honeycomb wallpaper, large clock, date, avatar, name and a password field](docs/screenshot.png)

## Why

People who run a Wayland compositor with a custom shell often get their lock screen from that shell. When the shell crashes or restarts, the lock goes with it and the session is exposed. `swaylock` and `hyprlock` survive that. Both need layouts and widgets to configure, and neither matches a minimal, dark, Noir-style desktop. noir-lock runs as its own process and speaks the standard `ext-session-lock-v1` protocol. It shows only the clock, the date, your photo, your name and a password field.

It is built for the [Noir Desktop](https://github.com/noir-desktop) setup, and it works on any compositor that implements `ext-session-lock-v1`. It is tested on Umbriel and Niri.

## Features

- Covers every monitor, and keeps the session locked if the locker process dies.
- Unlocks only after PAM accepts the password. There is no other unlock path.
- Shows a blurred, dimmed wallpaper (or a sharp, dimmed one with `blur = false`), a large clock, your avatar and your name.
- Fades in and out, and skips the animations when the desktop turns them off.
- Never fails to lock because of a bad config or a missing image.

## Install

On Arch Linux, build the `noir-lock` package from this repository. The package installs the binary, the PAM service, the systemd user unit and the license. Installing the PAM service needs root, and the lock cannot unlock without it:

```bash
git clone https://github.com/noir-desktop/noir-lock
cd noir-lock/packaging/arch
makepkg -si
```

Without a package manager, build with Rust 1.93+ and install by hand. You need GTK 4.10+, `gtk4-layer-shell` 1.3, the PAM development headers and `clang`:

```bash
cargo build --release --locked
sudo install -Dm755 target/release/noir-lock /usr/bin/noir-lock
sudo install -Dm644 packaging/pam.d/noir-lock /etc/pam.d/noir-lock
sudo install -Dm644 packaging/systemd/noir-lock.service /usr/lib/systemd/user/noir-lock.service
```

Or install the prebuilt Linux x86_64 files from a [release](https://github.com/noir-desktop/noir-lock/releases). You need `gtk4`, `gtk4-layer-shell` and `pam` installed. The tarball holds the binary, the PAM service and the systemd user unit at their final paths:

```bash
sudo tar -xzf noir-lock-linux-x86_64.tar.gz -C /
```

Start locking automatically with the observer, which locks on `loginctl lock-session` and before suspend:

```bash
systemctl --user enable --now noir-lock.service
```

Before you rely on it, open a second TTY (`Ctrl+Alt+F3`) and log in there, so you can recover if something goes wrong. See [the manual PAM test](docs/pam-manual-test.md) and [Recovery](#recovery) below.

## Usage

```bash
noir-lock
```

The lock covers all monitors and focuses the password field. Type your password and press `Enter`.

| Flag | Effect |
| --- | --- |
| `--monitor CONNECTOR` | Show the password field on this output (for example `DP-1`). Other outputs show only the background. |
| `--notify-locked` | Print `locked` once the session is locked. |
| `--watch` | Run the observer: lock on `loginctl lock-session` and before suspend (no window). |
| `-h`, `--help` | Show the help. |
| `-V`, `--version` | Show the version. |

Only one instance runs at a time. A second `noir-lock` exits silently while the first one is active.

Bind it to a key in your compositor. For example, with Niri:

```kdl
binds {
    Mod+L { spawn "noir-lock"; }
}
```

The three triggers are the `noir-lock` command, `loginctl lock-session` and suspend, the last two handled by the observer (`noir-lock.service`).

## Recovery

If the lock screen stays up with no password field, switch to a TTY with `Ctrl+Alt+F3`, log in and kill the locker:

```bash
pkill -x noir-lock
```

The compositor keeps the session locked (that is the `ext-session-lock-v1` contract). A new `noir-lock` instance recovers the session, so run it again from your graphical session and unlock with your password. If that fails, restart the compositor from the TTY.

## Configuration

Every key is optional. Copy [`docs/config.example.toml`](docs/config.example.toml) to `~/.config/noir-lock/config.toml`.

| Key | Default | Effect |
| --- | --- | --- |
| `wallpaper` | none (solid dark background) | An image, or a folder of images, shown blurred and dimmed on every monitor. With a folder, the lock picks a random image each time it starts. |
| `blur` | `true` | `false` removes the blur and leaves only the translucent dark layer over a sharp wallpaper. A sharp wallpaper loads up to 3840 px wide instead of 1000 px. |
| `avatar` | `~/.face`, then a neutral icon | Photo shown in a 160 px circle. |
| `name` | system account name | Name shown under the photo. |
| `monitor` | first monitor | Output that shows the password field. `--monitor` overrides this key. |

A wallpaper folder counts `png`, `jpg`, `jpeg` and `webp` files, in any letter case, skips hidden files and subfolders, and looks at the first 512 names in alphabetical order. A folder with no readable image gives the solid dark background and a warning on stderr.

Paths starting with `~` expand to your home directory. A missing or invalid file, or an unreadable image, falls back to the defaults and never prevents the lock.

## Development

```bash
cargo test
cargo clippy --all-targets
cargo fmt --check
```

The manual runbooks for a real session are in [`docs/`](docs/).

The stylesheet defaults come from the [`noir-ui`](https://github.com/noir-desktop/noir-ui) crate (tag `v0.1.0`, pinned in `Cargo.lock`). To develop against a sibling checkout, add an untracked `.cargo/config.toml`:

```toml
[patch."https://github.com/noir-desktop/noir-ui"]
noir-ui = { path = "../noir-ui/rust" }
```

## Security

- **Authentication:** the password goes only to PAM, through the `noir-lock` service, in a separate thread. The service uses `pam_unix` only, so there is no `faillock` lockout. The password is zeroed in memory after the attempt and is never logged or written to disk.
- **Fail closed:** a PAM error, a wrong password or an unreadable config never unlocks the session. If the process is killed, the compositor keeps the session locked (that is the `ext-session-lock-v1` contract). Recover from a TTY (`Ctrl+Alt+F3`), then log in and run `noir-lock` again or restart the compositor.
- **Boundaries:** it makes no network calls. The `noir-ui` crate is compiled in and runs no network code; it ships color and motion constants only. It reads its config file, the images that file names (when `wallpaper` is a folder, the image files in that folder) and `~/.face`. The single-instance guard is a lock file in `$XDG_RUNTIME_DIR`. The `--watch` observer talks to logind over the system D-Bus and starts another `noir-lock` process; nothing else spawns a command.
- **Root:** installing `/etc/pam.d/noir-lock` needs root. The binary runs as your user.
- **Limitation:** it is an alpha written by one person and has had no external audit.

To report a vulnerability, use the private vulnerability reporting on GitHub (the Security tab, "Report a vulnerability"). Do not open a public issue with exploit details.

## Contributing

Issues and pull requests are welcome. Run `cargo test`, `cargo clippy --all-targets` and `cargo fmt --check` before opening a pull request.

## Acknowledgements

Built on [`gtk4-session-lock`](https://crates.io/crates/gtk4-session-lock), [`gtk4-layer-shell`](https://github.com/wmww/gtk4-layer-shell) and [`pam-client`](https://crates.io/crates/pam-client).

## License

MIT, Fernando Moreira. See [LICENSE](LICENSE).
