//! Chooses the lock wallpaper when the `wallpaper` config key names a folder.

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::path::{Path, PathBuf};

/// Extensions the lock tries as wallpapers, compared without regard to case.
pub const IMAGE_EXTENSIONS: [&str; 4] = ["png", "jpg", "jpeg", "webp"];

/// A folder never costs more than this many entries, however large it is.
pub const MAX_CANDIDATES: usize = 512;

pub fn is_image_name(name: &str) -> bool {
    if name.starts_with('.') {
        return false;
    }
    let Some((_, extension)) = name.rsplit_once('.') else {
        return false;
    };
    IMAGE_EXTENSIONS
        .iter()
        .any(|known| extension.eq_ignore_ascii_case(known))
}

/// The image files of a folder: regular files with an image extension, sorted by name and
/// cut at `MAX_CANDIDATES`. An unreadable folder gives an empty list.
pub fn list_images(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut images: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .filter(|entry| is_image_name(&entry.file_name().to_string_lossy()))
        .map(|entry| entry.path())
        .filter(|path| std::fs::metadata(path).is_ok_and(|meta| meta.is_file()))
        .collect();
    images.sort();
    images.truncate(MAX_CANDIDATES);
    images
}

pub fn pick(candidates: &[PathBuf], seed: u64) -> Option<&PathBuf> {
    if candidates.is_empty() {
        return None;
    }
    candidates.get((seed % candidates.len() as u64) as usize)
}

/// A seed that differs on every call. `RandomState` is seeded randomly by the standard
/// library, which is enough to pick one image out of a handful.
pub fn random_seed() -> u64 {
    RandomState::new().build_hasher().finish()
}

/// The file to read for a configured wallpaper path. A folder gives one of its images,
/// or `None` when it holds none. Anything else is returned as it is, so the read fails
/// later in the usual way for a missing or unreadable file.
pub fn resolve(path: &Path, seed: u64) -> Option<PathBuf> {
    if path.is_dir() {
        let images = list_images(path);
        pick(&images, seed).cloned()
    } else {
        Some(path.to_path_buf())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicUsize, Ordering};

    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            let id = COUNTER.fetch_add(1, Ordering::SeqCst);
            let path = std::env::temp_dir()
                .join(format!("noir-lock-wallpapers-{}-{id}", std::process::id()));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }

        fn file(&self, name: &str) -> PathBuf {
            let path = self.0.join(name);
            fs::write(&path, b"x").unwrap();
            path
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn image_names_are_png_jpg_jpeg_and_webp_in_any_case() {
        for name in ["a.png", "b.JPG", "c.jpeg", "d.WebP", "e.Png"] {
            assert!(is_image_name(name), "{name} should count as an image");
        }
    }

    #[test]
    fn other_names_are_not_images() {
        for name in ["", "png", "e.gif", "f", "g.png.txt", ".hidden.png", "h.bmp"] {
            assert!(!is_image_name(name), "{name} should not count as an image");
        }
    }

    #[test]
    fn pick_of_nothing_is_none() {
        assert_eq!(pick(&[], 7), None);
    }

    #[test]
    fn pick_uses_the_seed_modulo_the_length() {
        let list = [
            PathBuf::from("a.png"),
            PathBuf::from("b.png"),
            PathBuf::from("c.png"),
        ];
        assert_eq!(pick(&list, 0), Some(&list[0]));
        assert_eq!(pick(&list, 4), Some(&list[1]));
        assert_eq!(pick(&list, u64::MAX), Some(&list[0]));
    }

    #[test]
    fn list_images_returns_only_regular_image_files_sorted() {
        let dir = TempDir::new();
        dir.file("b.png");
        dir.file("a.jpg");
        dir.file("notes.txt");
        dir.file(".hidden.png");
        fs::create_dir(dir.path().join("folder.png")).unwrap();
        let names: Vec<_> = list_images(dir.path())
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, ["a.jpg", "b.png"]);
    }

    #[test]
    fn list_images_is_capped_and_keeps_the_first_names() {
        let dir = TempDir::new();
        for i in 1..=MAX_CANDIDATES + 5 {
            dir.file(&format!("img-{i:04}.png"));
        }
        let found = list_images(dir.path());
        assert_eq!(found.len(), MAX_CANDIDATES);
        assert!(found[0].ends_with("img-0001.png"));
        assert!(found[MAX_CANDIDATES - 1].ends_with(format!("img-{MAX_CANDIDATES:04}.png")));
    }

    #[test]
    fn list_images_of_a_missing_folder_is_empty() {
        assert!(list_images(Path::new("/nonexistent/noir-lock-wallpapers")).is_empty());
    }

    #[test]
    fn a_file_resolves_to_itself_whatever_its_extension() {
        let dir = TempDir::new();
        let file = dir.file("wallpaper.bin");
        assert_eq!(resolve(&file, 3), Some(file));
    }

    #[test]
    fn a_folder_resolves_to_one_of_its_images() {
        let dir = TempDir::new();
        let a = dir.file("a.png");
        let b = dir.file("b.png");
        dir.file("c.txt");
        assert_eq!(resolve(dir.path(), 0), Some(a.clone()));
        assert_eq!(resolve(dir.path(), 1), Some(b));
        assert_eq!(resolve(dir.path(), 2), Some(a));
    }

    #[test]
    fn a_folder_without_images_resolves_to_nothing() {
        let dir = TempDir::new();
        dir.file("notes.txt");
        assert_eq!(resolve(dir.path(), 0), None);
    }

    #[test]
    fn a_missing_path_resolves_to_itself_and_the_read_fails_later() {
        let missing = PathBuf::from("/nonexistent/noir-lock-wallpaper.png");
        assert_eq!(resolve(&missing, 0), Some(missing));
    }

    #[test]
    fn two_seeds_differ() {
        assert_ne!(random_seed(), random_seed());
    }
}
