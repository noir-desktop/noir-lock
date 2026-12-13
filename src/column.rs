use crate::assets::Assets;
use crate::clock::{format_clock, format_date};
use crate::identity::Identity;
use crate::password_field::PasswordField;
use gtk4::{self as gtk, glib, prelude::*};
use std::rc::Rc;

pub struct Column {
    root: gtk::Box,
    clock: gtk::Label,
    date: gtk::Label,
}

impl Column {
    pub fn new(field: &Rc<PasswordField>, assets: &Rc<Assets>) -> Self {
        let root = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .halign(gtk::Align::Center)
            .valign(gtk::Align::Center)
            .vexpand(false)
            .spacing(0)
            .build();

        let clock = gtk::Label::builder()
            .halign(gtk::Align::Center)
            .css_classes(["noir-clock"])
            .build();
        root.append(&clock);

        let date = gtk::Label::builder()
            .halign(gtk::Align::Center)
            .margin_top(18)
            .css_classes(["noir-date"])
            .build();
        root.append(&date);

        let identity = Identity::new(assets);
        identity.widget().set_margin_top(34);
        root.append(identity.widget());

        field.widget().set_margin_top(26);
        root.append(field.widget());

        let column = Self { root, clock, date };
        column.update_time();
        column.start_ticker();
        column
    }

    pub fn widget(&self) -> &gtk::Box {
        &self.root
    }

    fn update_time(&self) {
        sync_time(&self.clock, &self.date);
    }

    fn start_ticker(&self) {
        let weak_clock = self.clock.downgrade();
        let weak_date = self.date.downgrade();
        glib::timeout_add_seconds_local(1, move || {
            let (Some(clock), Some(date)) = (weak_clock.upgrade(), weak_date.upgrade()) else {
                return glib::ControlFlow::Break;
            };
            sync_time(&clock, &date);
            glib::ControlFlow::Continue
        });
    }
}

fn sync_time(clock: &gtk::Label, date: &gtk::Label) {
    if let Ok(now) = glib::DateTime::now_local() {
        let clock_text = format_clock(now.hour() as u32, now.minute() as u32);
        if clock.text() != clock_text {
            clock.set_text(&clock_text);
        }
        let date_text = format_date(
            now.day_of_week() as u32,
            now.month() as u32,
            now.day_of_month() as u32,
        );
        if date.text() != date_text {
            date.set_text(&date_text);
        }
    }
}
