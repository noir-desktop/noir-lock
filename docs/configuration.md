# Configuration

Every key is optional. Copy [`config.example.toml`](config.example.toml) to `~/.config/noir-lock/config.toml`.

| Key | Default | Effect |
| --- | --- | --- |
| `wallpaper` | none (solid dark background) | An image, or a folder of images, shown blurred and dimmed on every monitor. With a folder, the lock picks a random image each time it starts. |
| `blur` | `true` | `false` removes the blur and leaves only the translucent dark layer over a sharp wallpaper. A sharp wallpaper loads up to 3840 px wide instead of 1000 px. |
| `avatar` | `~/.face`, then a neutral icon | Photo shown in a 160 px circle. |
| `name` | system account name | Name shown under the photo. |
| `monitor` | first monitor | Output that shows the password field. `--monitor` overrides this key. |

A wallpaper folder counts `png`, `jpg`, `jpeg` and `webp` files, in any letter case, skips hidden files and subfolders, and looks at the first 512 names in alphabetical order. A folder with no readable image gives the solid dark background and a warning on stderr.

Paths starting with `~` expand to your home directory. A missing or invalid file, or an unreadable image, falls back to the defaults and never prevents the lock.
