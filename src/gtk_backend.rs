use crate::monitor::pick_column_monitor;
use crate::session_lock::{LockError, LockEvent, Output, SessionLockBackend};
use gtk4::{gdk, prelude::*};
use gtk4_session_lock::Instance;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

#[derive(Clone, Default)]
pub struct LockEvents(Rc<RefCell<VecDeque<LockEvent>>>);

impl LockEvents {
    pub fn next_event(&self) -> Option<LockEvent> {
        self.0.borrow_mut().pop_front()
    }

    fn push(&self, event: LockEvent) {
        self.0.borrow_mut().push_back(event);
    }
}

#[derive(Default)]
struct Monitors {
    next_id: u32,
    entries: Vec<(Output, gdk::Monitor)>,
}

impl Monitors {
    fn register(&mut self, monitor: &gdk::Monitor) -> Output {
        if let Some((output, _)) = self.entries.iter().find(|(_, known)| known == monitor) {
            return output.clone();
        }

        let output = Output {
            id: self.next_id,
            connector: monitor.connector().unwrap_or_default().into(),
        };
        self.next_id += 1;
        self.entries.push((output.clone(), monitor.clone()));
        output
    }
}

pub struct GtkBackend {
    instance: Instance,
    monitors: Rc<RefCell<Monitors>>,
    configured_monitor: Option<String>,
    column_output: Option<u32>,
}

impl GtkBackend {
    pub fn new(configured_monitor: Option<String>) -> Result<(Self, LockEvents), LockError> {
        let display = gdk::Display::default()
            .ok_or_else(|| LockError::Backend("GTK display is unavailable".into()))?;
        let monitor_list = display.monitors();
        let monitors = Rc::new(RefCell::new(Monitors::default()));
        for monitor in monitor_list.iter::<gdk::Monitor>().flatten() {
            monitors.borrow_mut().register(&monitor);
        }

        let provider = gtk4::CssProvider::new();
        // Terminal Noir dark surface.base and text.primary.
        provider.load_from_data(".noir-lock-spike { background: #0B0B0C; color: #F4F4F5; }");
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );

        let instance = Instance::new();
        let events = LockEvents::default();
        let locked_events = events.clone();
        instance.connect_locked(move |_| locked_events.push(LockEvent::Locked));
        let unlocked_events = events.clone();
        instance.connect_unlocked(move |_| unlocked_events.push(LockEvent::Unlocked));
        let failed_events = events.clone();
        instance.connect_failed(move |_| failed_events.push(LockEvent::Finished));
        let monitor_events = events.clone();
        let added_monitors = monitors.clone();
        instance.connect_monitor(move |_, monitor| {
            let output = added_monitors.borrow_mut().register(monitor);
            monitor_events.push(LockEvent::OutputAdded(output));
        });
        let removed_events = events.clone();
        let removed_monitors = monitors.clone();
        monitor_list.connect_items_changed(move |list, _, removed, _| {
            if removed == 0 {
                return;
            }
            let current: Vec<_> = list.iter::<gdk::Monitor>().flatten().collect();
            removed_monitors
                .borrow_mut()
                .entries
                .retain(|(output, monitor)| {
                    let present = current.contains(monitor);
                    if !present {
                        removed_events.push(LockEvent::OutputRemoved(output.id));
                    }
                    present
                });
        });

        let backend = Self {
            instance,
            monitors,
            configured_monitor,
            column_output: None,
        };
        Ok((backend, events))
    }

    fn select_column(&mut self) {
        let outputs = self.outputs();
        let connectors: Vec<_> = outputs
            .iter()
            .map(|output| output.connector.clone())
            .collect();
        if let Some(choice) = pick_column_monitor(&connectors, self.configured_monitor.as_deref()) {
            self.column_output = Some(outputs[choice.index].id);
            if choice.fallback {
                eprintln!("warning: requested connector is unavailable; using the first output");
            }
        }
    }
}

impl SessionLockBackend for GtkBackend {
    fn is_supported(&self) -> bool {
        gtk4_session_lock::is_supported()
    }

    fn request_lock(&mut self) -> Result<(), LockError> {
        self.select_column();
        if self.instance.lock() {
            Ok(())
        } else {
            Err(LockError::Backend(
                "could not request the GTK session lock".into(),
            ))
        }
    }

    fn cover(&mut self, output: &Output) -> Result<(), LockError> {
        let monitor = self
            .monitors
            .borrow()
            .entries
            .iter()
            .find(|(known, _)| known.id == output.id)
            .map(|(_, monitor)| monitor.clone());
        let Some(monitor) = monitor else {
            // The output disappeared while its event was queued.
            return Ok(());
        };

        if self.column_output.is_none() {
            self.select_column();
        }
        let window = gtk4::Window::builder()
            .title("noir-lock spike")
            .decorated(false)
            .build();
        window.add_css_class("noir-lock-spike");
        if self.column_output == Some(output.id) {
            window.set_child(Some(&gtk4::Label::new(Some("noir-lock spike"))));
        }
        // The library assigns the lock-surface role and manages fullscreen sizing.
        self.instance.assign_window_to_monitor(&window, &monitor);
        Ok(())
    }

    fn request_unlock(&mut self) {
        self.instance.unlock();
    }

    fn outputs(&self) -> Vec<Output> {
        self.monitors
            .borrow()
            .entries
            .iter()
            .map(|(output, _)| output.clone())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session_lock::SessionLockBackend;

    fn assert_backend<B: SessionLockBackend>() {}

    #[test]
    fn gtk_backend_implements_the_interface() {
        assert_backend::<GtkBackend>();
    }
}
