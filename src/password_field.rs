use crate::auth::Password;
use crate::field_view::FieldView;
use gtk4::accessible::{Property, Relation, State};
use gtk4::glib::translate::ToGlibPtr;
use gtk4::{self as gtk, gdk, prelude::*};
use std::ffi::CStr;
use std::rc::Rc;

const PLACEHOLDER: &str = "Enter your password";

pub fn install_styles(display: &gdk::Display) {
    let provider = gtk::CssProvider::new();
    provider.load_from_data(&crate::theme::render_default_css());
    gtk::style_context_add_provider_for_display(
        display,
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
}

pub struct PasswordField {
    root: gtk::Box,
    pill: gtk::Box,
    entry: gtk::PasswordEntry,
    submit: gtk::Button,
    error_row: gtk::Box,
    message: gtk::Label,
}

impl Default for PasswordField {
    fn default() -> Self {
        Self::new()
    }
}

impl PasswordField {
    pub fn new() -> Self {
        let root = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .halign(gtk::Align::Center)
            .valign(gtk::Align::Center)
            .spacing(16)
            .build();
        let pill = gtk::Box::builder()
            .css_classes(["noir-password-pill"])
            .spacing(8)
            .build();

        let lock_icon = gtk::Image::from_icon_name("changes-prevent-symbolic");
        lock_icon.set_pixel_size(16);
        lock_icon.set_margin_start(14);
        lock_icon.update_state(&[State::Hidden(true)]);
        pill.append(&lock_icon);

        let entry = gtk::PasswordEntry::builder()
            .hexpand(true)
            .width_chars(1)
            .css_classes(["noir-password-entry"])
            .show_peek_icon(false)
            .placeholder_text(PLACEHOLDER)
            .build();
        entry.update_property(&[Property::Label("Password")]);
        let focus = gtk::EventControllerFocus::new();
        let weak_pill = pill.downgrade();
        focus.connect_contains_focus_notify(move |focus| {
            if let Some(pill) = weak_pill.upgrade() {
                if focus.contains_focus() {
                    pill.add_css_class("input-focused");
                } else {
                    pill.remove_css_class("input-focused");
                }
            }
        });
        entry.add_controller(focus);
        pill.append(&entry);

        let arrow = gtk::Image::from_icon_name("go-up-symbolic");
        arrow.set_pixel_size(16);
        arrow.set_halign(gtk::Align::Center);
        arrow.set_valign(gtk::Align::Center);
        let submit = gtk::Button::builder()
            .css_classes(["noir-password-submit"])
            .child(&arrow)
            .margin_end(6)
            .sensitive(false)
            .build();
        submit.update_property(&[Property::Label("Unlock")]);
        if let Some(text) = entry.delegate().and_downcast::<gtk::Text>() {
            let weak_submit = submit.downgrade();
            text.buffer().connect_length_notify(move |buffer| {
                if let Some(submit) = weak_submit.upgrade() {
                    submit.set_sensitive(buffer.length() > 0);
                }
            });
        }
        pill.append(&submit);
        root.append(&pill);

        let error_row = gtk::Box::builder()
            .css_classes(["noir-password-error"])
            .halign(gtk::Align::Center)
            .spacing(8)
            .opacity(0.0)
            .build();
        error_row.update_state(&[State::Hidden(true)]);
        let error_icon = gtk::Image::from_icon_name("dialog-warning-symbolic");
        error_icon.set_pixel_size(16);
        error_icon.update_state(&[State::Hidden(true)]);
        error_row.append(&error_icon);
        let message = gtk::Label::builder().wrap(true).build();
        error_row.append(&message);
        root.append(&error_row);
        entry.update_relation(&[Relation::ErrorMessage(&[message.upcast_ref()])]);

        Self {
            root,
            pill,
            entry,
            submit,
            error_row,
            message,
        }
    }

    pub fn widget(&self) -> &gtk::Box {
        &self.root
    }

    pub fn focus(&self) {
        self.entry.grab_focus();
    }

    pub(crate) fn forward_key(&self, controller: &gtk::EventControllerKey) -> bool {
        if !self.entry.is_mapped()
            || !self.entry.is_sensitive()
            || self.entry.root() == controller.widget().and_then(|widget| widget.root())
        {
            return false;
        }

        self.entry
            .delegate()
            .and_downcast::<gtk::Text>()
            .is_some_and(|text| controller.forward(&text))
    }

    pub fn connect_submit(&self, callback: impl Fn(Password) + 'static) {
        let callback = Rc::new(callback);
        let keyboard_callback = Rc::clone(&callback);
        self.entry
            .connect_activate(move |entry| submit(entry, &*keyboard_callback));
        let entry = self.entry.downgrade();
        self.submit.connect_clicked(move |button| {
            if button.is_sensitive()
                && let Some(entry) = entry.upgrade()
            {
                submit(&entry, &*callback);
            }
        });
    }

    pub fn apply(&self, view: &FieldView) {
        let was_enabled = self.entry.is_sensitive();
        if was_enabled
            && !view.enabled
            && let Some(root) = self.root.root()
        {
            // Let GtkText handle focus-out while it can still receive events.
            root.set_focus(gtk::Widget::NONE);
        }
        self.pill.set_sensitive(view.enabled);
        self.entry.set_placeholder_text(Some(if view.enabled {
            PLACEHOLDER
        } else {
            "••••••••"
        }));
        if view.enabled {
            self.pill.remove_css_class("verifying");
        } else {
            self.pill.add_css_class("verifying");
        }
        if view.error {
            self.pill.add_css_class("error");
            self.entry.set_text("");
        } else {
            self.pill.remove_css_class("error");
        }
        self.message.set_text(view.message.unwrap_or_default());
        self.error_row
            .set_opacity(if view.error { 1.0 } else { 0.0 });
        self.error_row.update_state(&[State::Hidden(!view.error)]);
        self.entry.update_state(&[
            State::Busy(!view.enabled),
            State::Invalid(if view.error {
                gtk::AccessibleInvalidState::True
            } else {
                gtk::AccessibleInvalidState::False
            }),
        ]);
        if view.enabled && (!was_enabled || view.error) {
            self.focus();
        }
    }
}

fn submit(entry: &gtk::PasswordEntry, callback: &dyn Fn(Password)) {
    if !entry.is_sensitive() {
        return;
    }

    // GTK owns this valid, NUL-terminated UTF-8 until the editable is mutated.
    // Borrow it only long enough to create the zeroizing buffer.
    let password = unsafe {
        let text =
            gtk::ffi::gtk_editable_get_text(entry.upcast_ref::<gtk::Editable>().to_glib_none().0);
        Password::new(CStr::from_ptr(text).to_str().unwrap_or_default())
    };
    entry.set_text("");
    callback(password);
}

#[cfg(test)]
mod tests {
    #[test]
    fn css_uses_only_design_tokens() {
        let css = crate::theme::render_default_css();
        let allowed = [
            "#0B0B0C", "#121214", "#18181B", "#222226", "#F4F4F5", "#A1A1AA", "#6B6B74", "#F5A623",
            "#FFB7B0",
        ];
        for token in css.split('#').skip(1) {
            let hex = format!("#{}", &token[..6]).to_uppercase();
            assert!(
                allowed.contains(&hex.as_str()),
                "color outside the tokens: {hex}"
            );
        }
    }

    #[test]
    fn css_sets_the_pill_size_from_the_design() {
        let css = crate::theme::render_default_css();
        assert!(css.contains("min-width: 360px"));
        assert!(css.contains("min-height: 44px"));
    }
}
