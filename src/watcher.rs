/// State machine of the `--watch` observer: pure logic, no GLib.
/// Every logind signal becomes an [`Event`]; every [`Action`] becomes one
/// concrete call in `watch.rs`. Anything not listed in the plan's
/// transition table produces no action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Started,
    LockSignal,
    PrepareForSleep(bool),
    ChildLocked,
    ChildExited,
    SpawnFailed,
    ReleaseTimer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    SpawnLock,
    TakeInhibitor,
    ReleaseInhibitor,
    StartReleaseTimer,
    CancelTimer,
}

#[derive(Debug, Default)]
pub struct Watcher {
    inhibitor_held: bool,
    child_running: bool,
    child_locked: bool,
    timer_pending: bool,
}

impl Watcher {
    pub fn new() -> Self {
        Self {
            inhibitor_held: false,
            child_running: false,
            child_locked: false,
            timer_pending: false,
        }
    }

    pub fn handle(&mut self, event: Event) -> Vec<Action> {
        match event {
            Event::Started => {
                self.inhibitor_held = true;
                vec![Action::TakeInhibitor]
            }
            Event::LockSignal => {
                if self.child_running {
                    Vec::new()
                } else {
                    self.child_running = true;
                    vec![Action::SpawnLock]
                }
            }
            Event::PrepareForSleep(true) => {
                if self.child_running {
                    if self.child_locked {
                        if self.inhibitor_held {
                            self.inhibitor_held = false;
                            vec![Action::ReleaseInhibitor]
                        } else {
                            Vec::new()
                        }
                    } else if self.inhibitor_held {
                        self.timer_pending = true;
                        vec![Action::StartReleaseTimer]
                    } else {
                        Vec::new()
                    }
                } else {
                    self.child_running = true;
                    if self.inhibitor_held {
                        self.timer_pending = true;
                        vec![Action::SpawnLock, Action::StartReleaseTimer]
                    } else {
                        vec![Action::SpawnLock]
                    }
                }
            }
            Event::ChildLocked => {
                self.child_locked = true;
                if self.inhibitor_held {
                    self.inhibitor_held = false;
                    self.timer_pending = false;
                    vec![Action::ReleaseInhibitor, Action::CancelTimer]
                } else {
                    Vec::new()
                }
            }
            Event::ReleaseTimer => {
                self.timer_pending = false;
                if self.inhibitor_held {
                    self.inhibitor_held = false;
                    vec![Action::ReleaseInhibitor]
                } else {
                    Vec::new()
                }
            }
            Event::ChildExited => {
                let locked = self.child_locked;
                self.child_running = false;
                self.child_locked = false;
                if self.inhibitor_held && !locked {
                    self.inhibitor_held = false;
                    self.timer_pending = false;
                    vec![Action::ReleaseInhibitor, Action::CancelTimer]
                } else {
                    Vec::new()
                }
            }
            Event::SpawnFailed => {
                self.child_running = false;
                if self.inhibitor_held {
                    self.inhibitor_held = false;
                    self.timer_pending = false;
                    vec![Action::ReleaseInhibitor, Action::CancelTimer]
                } else {
                    Vec::new()
                }
            }
            Event::PrepareForSleep(false) => {
                self.timer_pending = false;
                if self.inhibitor_held {
                    vec![Action::CancelTimer]
                } else {
                    self.inhibitor_held = true;
                    vec![Action::TakeInhibitor, Action::CancelTimer]
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn armed() -> Watcher {
        let mut watcher = Watcher::new();
        let _ = watcher.handle(Event::Started);
        watcher
    }

    #[test]
    fn new_watcher_holds_nothing() {
        let watcher = Watcher::new();
        assert!(!watcher.inhibitor_held);
        assert!(!watcher.child_running);
        assert!(!watcher.child_locked);
        assert!(!watcher.timer_pending);
    }

    #[test]
    fn started_takes_the_inhibitor() {
        let mut watcher = Watcher::new();
        assert_eq!(watcher.handle(Event::Started), vec![Action::TakeInhibitor]);
    }

    #[test]
    fn sleep_before_suspend_spawns_and_arms_the_release_timer() {
        let mut watcher = armed();
        assert_eq!(
            watcher.handle(Event::PrepareForSleep(true)),
            vec![Action::SpawnLock, Action::StartReleaseTimer]
        );
    }

    #[test]
    fn child_locked_releases_the_inhibitor_and_cancels_the_timer() {
        let mut watcher = armed();
        let _ = watcher.handle(Event::PrepareForSleep(true));
        assert_eq!(
            watcher.handle(Event::ChildLocked),
            vec![Action::ReleaseInhibitor, Action::CancelTimer]
        );
    }

    #[test]
    fn second_lock_signal_while_child_runs_is_ignored() {
        let mut watcher = armed();
        assert_eq!(watcher.handle(Event::LockSignal), vec![Action::SpawnLock]);
        assert!(watcher.handle(Event::LockSignal).is_empty());
    }

    #[test]
    fn child_exiting_without_locking_releases_without_waiting() {
        let mut watcher = armed();
        let _ = watcher.handle(Event::PrepareForSleep(true));
        assert_eq!(
            watcher.handle(Event::ChildExited),
            vec![Action::ReleaseInhibitor, Action::CancelTimer]
        );
    }

    #[test]
    fn failed_spawn_releases_without_waiting() {
        let mut watcher = armed();
        let _ = watcher.handle(Event::PrepareForSleep(true));
        assert_eq!(
            watcher.handle(Event::SpawnFailed),
            vec![Action::ReleaseInhibitor, Action::CancelTimer]
        );
    }

    #[test]
    fn wake_without_inhibitor_takes_a_new_one() {
        let mut watcher = armed();
        let _ = watcher.handle(Event::PrepareForSleep(true));
        let _ = watcher.handle(Event::ChildLocked);
        assert_eq!(
            watcher.handle(Event::PrepareForSleep(false)),
            vec![Action::TakeInhibitor, Action::CancelTimer]
        );
    }

    #[test]
    fn release_timer_without_inhibitor_does_nothing() {
        let mut watcher = Watcher::new();
        assert!(watcher.handle(Event::ReleaseTimer).is_empty());
    }
}
