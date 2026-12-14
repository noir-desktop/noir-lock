use crate::assets::Assets;
use gtk4::{self as gtk, prelude::*};
use std::rc::Rc;

/// CSS classes of the wallpaper picture: the blur is the default, and `noir-backdrop-sharp`
/// turns it off while the dark layer on top stays.
pub fn picture_classes(blur: bool) -> Vec<&'static str> {
    let mut classes = vec!["noir-backdrop-picture"];
    if !blur {
        classes.push("noir-backdrop-sharp");
    }
    classes
}

pub struct Backdrop {
    overlay: gtk::Overlay,
}

impl Backdrop {
    pub fn new(assets: &Rc<Assets>) -> Self {
        let picture = gtk::Picture::new();
        picture.set_content_fit(gtk::ContentFit::Cover);
        for class in picture_classes(assets.blur()) {
            picture.add_css_class(class);
        }
        picture.set_hexpand(true);
        picture.set_vexpand(true);
        if let Some(texture) = assets.wallpaper() {
            picture.set_paintable(Some(&texture));
        }

        let dim = gtk::Box::new(gtk::Orientation::Vertical, 0);
        dim.add_css_class("noir-backdrop-dim");
        dim.set_hexpand(true);
        dim.set_vexpand(true);

        let overlay = gtk::Overlay::new();
        overlay.set_child(Some(&picture));
        overlay.add_overlay(&dim);

        let weak_picture = picture.downgrade();
        let weak_assets = Rc::downgrade(assets);
        assets.connect_changed(move || {
            if let (Some(picture), Some(assets)) = (weak_picture.upgrade(), weak_assets.upgrade())
                && let Some(texture) = assets.wallpaper()
            {
                picture.set_paintable(Some(&texture));
            }
        });

        Self { overlay }
    }

    pub fn widget(&self) -> &gtk::Overlay {
        &self.overlay
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blurred_backdrop_keeps_only_the_picture_class() {
        assert_eq!(picture_classes(true), ["noir-backdrop-picture"]);
    }

    #[test]
    fn sharp_backdrop_adds_the_sharp_class() {
        assert_eq!(
            picture_classes(false),
            ["noir-backdrop-picture", "noir-backdrop-sharp"]
        );
    }

    #[test]
    fn the_stylesheet_removes_the_filter_for_the_sharp_class() {
        let css = crate::theme::render_default_css();
        assert!(css.contains(".noir-backdrop-picture.noir-backdrop-sharp"));
        let start = css
            .find(".noir-backdrop-picture.noir-backdrop-sharp")
            .unwrap();
        assert!(
            css[start..]
                .lines()
                .take(3)
                .any(|l| l.contains("filter: none"))
        );
    }

    #[test]
    fn the_dark_layer_stays_in_both_modes() {
        let css = crate::theme::render_default_css();
        assert!(css.contains(".noir-backdrop-dim"));
        assert!(css.contains("rgba(11, 11, 12, 0.78)"));
    }
}
