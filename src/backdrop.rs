use crate::assets::Assets;
use gtk4::{self as gtk, prelude::*};
use std::rc::Rc;

pub struct Backdrop {
    overlay: gtk::Overlay,
}

impl Backdrop {
    pub fn new(assets: &Rc<Assets>) -> Self {
        let picture = gtk::Picture::new();
        picture.set_content_fit(gtk::ContentFit::Cover);
        picture.add_css_class("noir-backdrop-picture");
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
