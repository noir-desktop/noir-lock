use crate::config::{self, Config};
use crate::wallpapers;
use gtk4::{gdk, gdk_pixbuf, gio, glib, prelude::*};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

pub const MAX_WALLPAPER_WIDTH: i32 = 1000;
/// Without the blur the wallpaper stays sharp, so it keeps more of its resolution.
pub const MAX_SHARP_WALLPAPER_WIDTH: i32 = 3840;
pub const AVATAR_SIZE: i32 = noir_ui::avatar::AVATAR_SIZE - noir_ui::avatar::AVATAR_BORDER_WIDTH;

pub fn max_wallpaper_width(blur: bool) -> i32 {
    if blur {
        MAX_WALLPAPER_WIDTH
    } else {
        MAX_SHARP_WALLPAPER_WIDTH
    }
}

pub struct Assets {
    config: Config,
    wallpaper: RefCell<Option<gdk::Texture>>,
    avatar: RefCell<Option<gdk::Texture>>,
    name: RefCell<Option<String>>,
    changed: RefCell<Vec<Box<dyn Fn()>>>,
}

impl Assets {
    pub fn new(config: Config) -> Rc<Self> {
        let name = RefCell::new(config.name.clone());
        Rc::new(Self {
            config,
            wallpaper: RefCell::new(None),
            avatar: RefCell::new(None),
            name,
            changed: RefCell::new(Vec::new()),
        })
    }

    pub fn blur(&self) -> bool {
        self.config.blur
    }

    pub fn wallpaper(&self) -> Option<gdk::Texture> {
        self.wallpaper.borrow().clone()
    }

    pub fn avatar(&self) -> Option<gdk::Texture> {
        self.avatar.borrow().clone()
    }

    pub fn display_name(&self) -> Option<String> {
        self.name.borrow().clone()
    }

    pub fn set_avatar(&self, texture: Option<gdk::Texture>) {
        let Some(texture) = texture else {
            return;
        };
        self.avatar.borrow_mut().replace(texture);
        self.emit_changed();
    }

    pub fn set_display_name(&self, name: String) {
        self.name.borrow_mut().replace(name);
        self.emit_changed();
    }

    pub fn connect_changed(&self, callback: impl Fn() + 'static) {
        self.changed.borrow_mut().push(Box::new(callback));
    }

    pub fn load_in_background(self: &Rc<Self>) {
        if let Some(path) = self.config.wallpaper.clone() {
            let blur = self.config.blur;
            let this = Rc::clone(self);
            glib::spawn_future_local(async move {
                let bytes = gio::spawn_blocking(move || {
                    wallpapers::resolve(&path, wallpapers::random_seed())
                        .and_then(|file| read_regular_file(&file))
                })
                .await
                .ok()
                .flatten();
                let Some(bytes) = bytes else {
                    eprintln!(
                        "warning: ignoring lock wallpaper; no readable image found; using the default"
                    );
                    return;
                };
                if let Some(texture) = texture_from_bytes(&bytes, max_wallpaper_width(blur)) {
                    this.wallpaper.borrow_mut().replace(texture);
                    this.emit_changed();
                } else {
                    eprintln!("warning: ignoring unreadable lock wallpaper; using the default");
                }
            });
        }

        let home = home_dir();
        let candidates = config::avatar_candidates(&self.config, &home);
        let need_system_name = self.name.borrow().is_none();
        let this = Rc::clone(self);
        glib::spawn_future_local(async move {
            let (avatar_bytes, system_name) = gio::spawn_blocking(move || {
                let bytes = candidates.iter().find_map(|path| read_regular_file(path));
                let system = if need_system_name {
                    system_display_name()
                } else {
                    None
                };
                (bytes, system)
            })
            .await
            .ok()
            .unwrap_or((None, None));
            if let Some(bytes) = avatar_bytes {
                match avatar_texture_from_bytes(&bytes, AVATAR_SIZE) {
                    Some(texture) => {
                        this.avatar.borrow_mut().replace(texture);
                        this.emit_changed();
                    }
                    None => eprintln!("warning: ignoring unreadable lock avatar; using the icon"),
                }
            }
            if let Some(name) = system_name
                && this.name.borrow().is_none()
            {
                this.name.borrow_mut().replace(name);
                this.emit_changed();
            }
        });
    }

    fn emit_changed(&self) {
        for callback in self.changed.borrow().iter() {
            callback();
        }
    }
}

fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default()
}

fn system_display_name() -> Option<String> {
    let user = nix::unistd::User::from_uid(nix::unistd::getuid()).ok()??;
    let gecos = user.gecos.to_string_lossy();
    let first = gecos.split(',').next().unwrap_or("").trim();
    if first.is_empty() {
        Some(user.name)
    } else {
        Some(first.to_string())
    }
}

fn read_regular_file(path: &Path) -> Option<Vec<u8>> {
    let metadata = std::fs::metadata(path).ok()?;
    if !metadata.is_file() {
        return None;
    }
    std::fs::read(path).ok()
}

fn pixbuf_from_bytes(bytes: &[u8]) -> Option<gdk_pixbuf::Pixbuf> {
    let loader = gdk_pixbuf::PixbufLoader::new();
    loader.write(bytes).ok()?;
    loader.close().ok()?;
    loader.pixbuf()
}

fn avatar_texture_from_bytes(bytes: &[u8], size: i32) -> Option<gdk::Texture> {
    let pixbuf = pixbuf_from_bytes(bytes)?;
    let cropped = crop_cover_square(&pixbuf, size)?;
    Some(gdk::Texture::for_pixbuf(&cropped))
}

fn crop_cover_square(pixbuf: &gdk_pixbuf::Pixbuf, size: i32) -> Option<gdk_pixbuf::Pixbuf> {
    let width = pixbuf.width();
    let height = pixbuf.height();
    if width <= 0 || height <= 0 || size <= 0 {
        return None;
    }
    let (scaled_w, scaled_h) = if width <= height {
        let h = ((i64::from(height) * i64::from(size) + i64::from(width) - 1) / i64::from(width))
            as i32;
        (size, h.max(size))
    } else {
        let w = ((i64::from(width) * i64::from(size) + i64::from(height) - 1) / i64::from(height))
            as i32;
        (w.max(size), size)
    };
    let scaled = pixbuf.scale_simple(scaled_w, scaled_h, gdk_pixbuf::InterpType::Bilinear)?;
    let x = (scaled_w - size) / 2;
    let y = (scaled_h - size) / 2;
    Some(scaled.new_subpixbuf(x, y, size, size))
}

fn texture_from_bytes(bytes: &[u8], max_width: i32) -> Option<gdk::Texture> {
    let pixbuf = pixbuf_from_bytes(bytes)?;
    let width = pixbuf.width();
    let pixbuf = if width > max_width {
        let height = pixbuf.height();
        let scaled_height = (i64::from(height) * i64::from(max_width) / i64::from(width)) as i32;
        pixbuf.scale_simple(
            max_width,
            scaled_height.max(1),
            gdk_pixbuf::InterpType::Bilinear,
        )?
    } else {
        pixbuf
    };
    Some(gdk::Texture::for_pixbuf(&pixbuf))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TINY_XPM: &[u8] =
        b"/* XPM */\nstatic const char *tiny[] = {\n\"1 1 1 1\",\n\"a c #000000\",\n\"a\"};\n";

    #[test]
    fn garbage_bytes_decode_to_nothing() {
        assert!(pixbuf_from_bytes(b"not an image").is_none());
    }

    #[test]
    fn tiny_xpm_decodes_to_a_single_pixel() {
        let pixbuf = pixbuf_from_bytes(TINY_XPM).expect("tiny XPM must decode");
        assert_eq!((pixbuf.width(), pixbuf.height()), (1, 1));
    }

    #[test]
    fn avatar_crop_scales_wide_tall_and_tiny_images_to_square() {
        for (w, h) in [(400, 200), (200, 400), (1, 1)] {
            let pixbuf =
                gdk_pixbuf::Pixbuf::new(gdk_pixbuf::Colorspace::Rgb, false, 8, w, h).unwrap();
            let cropped = crop_cover_square(&pixbuf, AVATAR_SIZE).unwrap();
            assert_eq!(
                (cropped.width(), cropped.height()),
                (AVATAR_SIZE, AVATAR_SIZE)
            );
        }
    }

    #[test]
    fn slots_start_empty_and_observers_fire_on_fill() {
        let assets = Assets::new(Config::default());
        assert!(assets.wallpaper().is_none());
        assert!(assets.avatar().is_none());
        assert!(assets.display_name().is_none());
        let fired = Rc::new(RefCell::new(0));
        let weak = Rc::clone(&fired);
        assets.connect_changed(move || {
            *weak.borrow_mut() += 1;
        });
        assets.set_display_name("Tester".into());
        assert_eq!(assets.display_name().as_deref(), Some("Tester"));
        assert_eq!(*fired.borrow(), 1);
    }

    #[test]
    fn wallpaper_width_limit_follows_the_blur() {
        assert_eq!(max_wallpaper_width(true), MAX_WALLPAPER_WIDTH);
        assert_eq!(max_wallpaper_width(false), MAX_SHARP_WALLPAPER_WIDTH);
        const { assert!(MAX_SHARP_WALLPAPER_WIDTH > MAX_WALLPAPER_WIDTH) };
    }

    #[test]
    fn assets_report_the_configured_blur() {
        assert!(Assets::new(Config::default()).blur());
        let config = Config {
            blur: false,
            ..Config::default()
        };
        assert!(!Assets::new(config).blur());
    }
}
