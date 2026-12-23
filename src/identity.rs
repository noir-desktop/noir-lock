use crate::assets::{AVATAR_SIZE, Assets};
use gtk4::accessible::Property;
use gtk4::{self as gtk, pango, prelude::*};
use std::rc::Rc;

pub struct Identity {
    root: gtk::Box,
    picture: gtk::Image,
    fallback: gtk::Image,
    name: gtk::Label,
}

impl Identity {
    pub fn new(assets: &Rc<Assets>) -> Self {
        let root = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .halign(gtk::Align::Center)
            .valign(gtk::Align::Center)
            .vexpand(false)
            .spacing(26)
            .build();

        let frame = gtk::Box::builder()
            .halign(gtk::Align::Center)
            .valign(gtk::Align::Center)
            .overflow(gtk::Overflow::Hidden)
            .css_classes(["noir-avatar"])
            .build();

        let picture = gtk::Image::new();
        picture.set_pixel_size(AVATAR_SIZE);
        picture.set_halign(gtk::Align::Center);
        picture.set_valign(gtk::Align::Center);
        picture.update_property(&[Property::Label("Profile photo")]);

        let fallback = gtk::Image::from_icon_name("avatar-default-symbolic");
        fallback.set_pixel_size(noir_ui::avatar::AVATAR_FALLBACK_ICON_SIZE);
        fallback.set_halign(gtk::Align::Center);
        fallback.set_valign(gtk::Align::Center);
        fallback.add_css_class("noir-avatar-fallback");

        frame.append(&picture);
        frame.append(&fallback);
        root.append(&frame);

        let name = gtk::Label::builder()
            .halign(gtk::Align::Center)
            .css_classes(["noir-identity-name"])
            .wrap(false)
            .ellipsize(pango::EllipsizeMode::End)
            .width_request(360)
            .build();
        root.append(&name);

        let identity = Self {
            root,
            picture,
            fallback,
            name,
        };
        identity.refresh(assets);

        let weak_picture = identity.picture.downgrade();
        let weak_fallback = identity.fallback.downgrade();
        let weak_name = identity.name.downgrade();
        let weak_assets = Rc::downgrade(assets);
        assets.connect_changed(move || {
            let Some(assets) = weak_assets.upgrade() else {
                return;
            };
            if let Some(picture) = weak_picture.upgrade() {
                match assets.avatar() {
                    Some(texture) => {
                        picture.set_paintable(Some(&texture));
                        picture.set_visible(true);
                    }
                    None => picture.set_visible(false),
                }
            }
            if let Some(fallback) = weak_fallback.upgrade() {
                fallback.set_visible(assets.avatar().is_none());
            }
            if let (Some(name), Some(display)) = (weak_name.upgrade(), assets.display_name()) {
                name.set_text(&display);
            }
        });

        identity
    }

    pub fn widget(&self) -> &gtk::Box {
        &self.root
    }

    fn refresh(&self, assets: &Assets) {
        match assets.avatar() {
            Some(texture) => {
                self.picture.set_paintable(Some(&texture));
                self.picture.set_visible(true);
                self.fallback.set_visible(false);
            }
            None => {
                self.picture.set_visible(false);
                self.fallback.set_visible(true);
            }
        }
        self.name
            .set_text(assets.display_name().as_deref().unwrap_or_default());
    }
}
