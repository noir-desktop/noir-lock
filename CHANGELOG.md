# Changelog

All notable changes to this project are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/).

## [0.5.1](https://github.com/noir-desktop/noir-lock/compare/v0.5.0...v0.5.1) (2026-12-23)


### Bug Fixes

* **lock:** style the password input as the Paper pill with noir-ui primitives ([ac7d3f3](https://github.com/noir-desktop/noir-lock/commit/ac7d3f3457f5c0537253f9feca93fcca7dee217e))

## [0.5.0](https://github.com/noir-desktop/noir-lock/compare/v0.4.0...v0.5.0) (2026-12-23)


### Features

* **config:** prefer noir-shell profile and wallpaper over lock defaults ([f7cfebc](https://github.com/noir-desktop/noir-lock/commit/f7cfebcc2579962c980db063820223ba38f0c895))
* **ui:** use noir-ui v0.9.0 avatar tokens and amber border ([39623d1](https://github.com/noir-desktop/noir-lock/commit/39623d1d619a22886236fe397483a9d5b6f7d670))

## [0.4.0](https://github.com/noir-desktop/noir-lock/compare/v0.3.1...v0.4.0) (2026-12-23)


### Features

* **config:** read noir-shell profile as fallback ([a2d09f7](https://github.com/noir-desktop/noir-lock/commit/a2d09f78c5a690a8d69302454c8f527f6fe65345))

## [0.3.1](https://github.com/noir-desktop/noir-lock/compare/v0.3.0...v0.3.1) (2026-12-21)


### Bug Fixes

* **release:** omit the component prefix from release tags ([56f98f8](https://github.com/noir-desktop/noir-lock/commit/56f98f8449189a321aad9bafc7f993268ebf26f1))

## [Unreleased]

## [0.3.0] - 2026-12-17

### Changed

- Render the lock screen stylesheet through the `noir-ui` Rust crate (`v0.8.1`) instead of duplicating palette tokens locally.

---

## [0.2.0] - 2026-12-13

### Added

- Accept a folder in the `wallpaper` config key: the lock picks a random `png`, `jpg`, `jpeg` or `webp` image from it each time it starts, with no new dependency. A folder with no readable image keeps the solid dark background and warns on stderr.
- Add a `blur` config key. `blur = false` removes the blur and leaves only the translucent dark layer over a sharp wallpaper, which then loads up to 3840 px wide instead of 1000 px.
- Attach the Linux binary and the PAM files to each GitHub release from CI, and document the release tarball install.

### Changed

- Replace the README screenshot with the sharp honeycomb wallpaper.

## [0.1.0] - 2026-12-13

First release. Alpha: it locks and unlocks on Umbriel and Niri, and has not been in daily use for long.

### Added

- Lock the Wayland session on every monitor with `ext-session-lock-v1`, through `gtk4-session-lock`, and keep it locked if the process dies.
- Unlock only after PAM approves the password, through the `noir-lock` PAM service, with a worker thread, a wrong-password message and zeroed password memory.
- Show a blurred wallpaper, a large clock and date, the avatar, the name and an accessible password field, as in the Noir design.
- Fade the screen in and out, and skip the animations when the desktop turns them off.
- Read the wallpaper, avatar, name and password field monitor from `~/.config/noir-lock/config.toml`. A missing or invalid file never prevents the lock.
- Add `--monitor CONNECTOR` to choose the monitor that shows the password field. It overrides the `monitor` key of the config.
- Add `--watch`, a logind observer that locks on `loginctl lock-session` and before suspend, with a sleep delay inhibitor, and a systemd user unit to run it.
- Allow one lock instance at a time with a `flock` guard.
- Add an Arch Linux `PKGBUILD` that installs the binary, the PAM service and the user unit.
- Add Arch container CI (`fmt`, `clippy` and tests) and Dependabot.

### Fixed

- Route keyboard input across all lock surfaces and release focus before the password field is disabled.
- Use the logind bus name for calls and signal subscriptions.

### Security

- Require a PAM approval to unlock, and fail closed on any PAM or config error.

---

[Unreleased]: https://github.com/noir-desktop/noir-lock/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/noir-desktop/noir-lock/releases/tag/v0.2.0
[0.1.0]: https://github.com/noir-desktop/noir-lock/releases/tag/v0.1.0
