use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Output {
    pub id: u32,
    pub connector: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum LockError {
    NotSupported,
    Refused,
    NotLocked,
    Backend(String),
}

impl fmt::Display for LockError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotSupported => {
                formatter.write_str("compositor does not support ext-session-lock-v1")
            }
            Self::Refused => formatter.write_str("compositor refused the session lock"),
            Self::NotLocked => formatter.write_str("session lock has not been confirmed"),
            Self::Backend(message) => formatter.write_str(message),
        }
    }
}

impl std::error::Error for LockError {}

#[derive(Debug)]
pub enum LockEvent {
    Locked,
    Finished,
    Unlocked,
    OutputAdded(Output),
    OutputRemoved(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Idle,
    Locking,
    Locked,
    Unlocking,
    Unlocked,
    Failed,
}

pub trait SessionLockBackend {
    fn is_supported(&self) -> bool;
    fn request_lock(&mut self) -> Result<(), LockError>;
    fn cover(&mut self, output: &Output) -> Result<(), LockError>;
    fn output_removed(&mut self, _id: u32) {}
    /// Starts the exit fade on every covered window. The session stays
    /// locked; call [`SessionLock::unlock`] after the fade to release it.
    fn begin_exit(&mut self);
    fn request_unlock(&mut self);
    fn outputs(&self) -> Vec<Output>;
}

pub struct SessionLock<B> {
    backend: B,
    state: State,
    covered: Vec<u32>,
}

impl<B: SessionLockBackend> SessionLock<B> {
    pub fn new(backend: B) -> Self {
        Self {
            backend,
            state: State::Idle,
            covered: Vec::new(),
        }
    }

    pub fn state(&self) -> State {
        self.state
    }

    pub fn covered(&self) -> &[u32] {
        &self.covered
    }

    pub fn lock(&mut self) -> Result<(), LockError> {
        if self.state != State::Idle {
            return Err(LockError::Backend("session lock already used".into()));
        }
        let result = if self.backend.is_supported() {
            self.backend.request_lock()
        } else {
            Err(LockError::NotSupported)
        };
        self.state = if result.is_ok() {
            State::Locking
        } else {
            State::Failed
        };
        result
    }

    pub fn handle(&mut self, event: LockEvent) -> Result<(), LockError> {
        match event {
            LockEvent::Locked if self.state == State::Locking => {
                for output in self.backend.outputs() {
                    self.cover(&output)?;
                }
                self.state = State::Locked;
            }
            LockEvent::Unlocked if self.state == State::Unlocking => {
                self.state = State::Unlocked;
                self.covered.clear();
            }
            LockEvent::Finished if matches!(self.state, State::Locking | State::Locked) => {
                self.state = State::Failed;
                return Err(LockError::Refused);
            }
            LockEvent::OutputAdded(output)
                if matches!(self.state, State::Locking | State::Locked) =>
            {
                self.cover(&output)?;
            }
            LockEvent::OutputRemoved(id) => {
                self.covered.retain(|covered| *covered != id);
                self.backend.output_removed(id);
            }
            _ => {}
        }
        Ok(())
    }

    fn cover(&mut self, output: &Output) -> Result<(), LockError> {
        if !self.covered.contains(&output.id) {
            if let Err(error) = self.backend.cover(output) {
                self.state = State::Failed;
                return Err(error);
            }
            self.covered.push(output.id);
        }
        Ok(())
    }

    pub fn begin_exit(&mut self) {
        if self.state != State::Locked {
            return;
        }
        self.backend.begin_exit();
    }

    pub fn unlock(&mut self) -> Result<(), LockError> {
        if self.state != State::Locked {
            return Err(LockError::NotLocked);
        }
        self.state = State::Unlocking;
        self.backend.request_unlock();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[derive(Default)]
    struct Fake {
        supported: bool,
        outputs: Vec<Output>,
        log: Rc<RefCell<Vec<String>>>,
    }

    impl SessionLockBackend for Fake {
        fn is_supported(&self) -> bool {
            self.supported
        }
        fn request_lock(&mut self) -> Result<(), LockError> {
            self.log.borrow_mut().push("request_lock".into());
            Ok(())
        }
        fn cover(&mut self, output: &Output) -> Result<(), LockError> {
            self.log.borrow_mut().push(format!("cover {}", output.id));
            Ok(())
        }
        fn output_removed(&mut self, id: u32) {
            self.log.borrow_mut().push(format!("remove {id}"));
        }
        fn begin_exit(&mut self) {
            self.log.borrow_mut().push("begin_exit".into());
        }
        fn request_unlock(&mut self) {
            self.log.borrow_mut().push("unlock".into());
        }
        fn outputs(&self) -> Vec<Output> {
            self.outputs.clone()
        }
    }

    fn out(id: u32) -> Output {
        Output {
            id,
            connector: format!("DP-{id}"),
        }
    }

    fn fake(outputs: Vec<Output>) -> (Fake, Rc<RefCell<Vec<String>>>) {
        let log = Rc::new(RefCell::new(Vec::new()));
        (
            Fake {
                supported: true,
                outputs,
                log: log.clone(),
            },
            log,
        )
    }

    fn locked(outputs: Vec<Output>) -> (SessionLock<Fake>, Rc<RefCell<Vec<String>>>) {
        let (backend, log) = fake(outputs);
        let mut lock = SessionLock::new(backend);
        lock.lock().unwrap();
        lock.handle(LockEvent::Locked).unwrap();
        (lock, log)
    }

    #[test]
    fn lock_covers_every_output() {
        let (lock, _) = locked(vec![out(1), out(2)]);
        assert_eq!(lock.state(), State::Locked);
        assert_eq!(lock.covered(), &[1, 2]);
    }

    #[test]
    fn output_added_while_locked_is_covered() {
        let (mut lock, _) = locked(vec![out(1)]);
        lock.handle(LockEvent::OutputAdded(out(3))).unwrap();
        assert_eq!(lock.covered(), &[1, 3]);
    }

    #[test]
    fn removed_output_notifies_the_backend() {
        let (mut lock, log) = locked(vec![out(1), out(2)]);
        lock.handle(LockEvent::OutputRemoved(1)).unwrap();
        assert_eq!(lock.covered(), &[2]);
        assert!(log.borrow().contains(&"remove 1".to_string()));
    }

    #[test]
    fn unlock_releases_the_session() {
        let (mut lock, log) = locked(vec![out(1)]);
        lock.unlock().unwrap();
        assert_eq!(lock.state(), State::Unlocking);
        lock.handle(LockEvent::Unlocked).unwrap();
        assert_eq!(lock.state(), State::Unlocked);
        assert!(log.borrow().contains(&"unlock".to_string()));
    }

    #[test]
    fn unlock_waits_for_the_unlocked_event() {
        let (mut lock, log) = locked(vec![out(1)]);
        lock.unlock().unwrap();
        assert_eq!(lock.state(), State::Unlocking);
        assert!(log.borrow().contains(&"unlock".to_string()));
        lock.handle(LockEvent::Unlocked).unwrap();
        assert_eq!(lock.state(), State::Unlocked);
    }

    #[test]
    fn unlocked_event_without_a_request_is_ignored() {
        let (mut lock, _) = locked(vec![out(1)]);
        lock.handle(LockEvent::Unlocked).unwrap();
        assert_eq!(lock.state(), State::Locked);
    }

    #[test]
    fn begin_exit_notifies_the_backend_but_stays_locked() {
        let (mut lock, log) = locked(vec![out(1)]);
        lock.begin_exit();
        assert_eq!(lock.state(), State::Locked);
        assert!(log.borrow().contains(&"begin_exit".to_string()));
    }

    #[test]
    fn begin_exit_outside_locked_is_ignored() {
        let (backend, log) = fake(vec![out(1)]);
        let mut lock = SessionLock::new(backend);
        lock.lock().unwrap();
        lock.begin_exit();
        assert!(!log.borrow().contains(&"begin_exit".to_string()));
    }

    #[test]
    fn unlock_before_locked_is_refused() {
        let (backend, log) = fake(vec![out(1)]);
        let mut lock = SessionLock::new(backend);
        lock.lock().unwrap();
        assert!(lock.unlock().is_err());
        assert!(!log.borrow().contains(&"unlock".to_string()));
    }

    #[test]
    fn unsupported_compositor_never_reports_locked() {
        let (mut backend, log) = fake(vec![out(1)]);
        backend.supported = false;
        let mut lock = SessionLock::new(backend);
        assert_eq!(lock.lock(), Err(LockError::NotSupported));
        assert_eq!(lock.state(), State::Failed);
        assert!(!log.borrow().contains(&"request_lock".to_string()));
    }

    #[test]
    fn finished_while_locking_fails() {
        let (backend, _) = fake(vec![out(1)]);
        let mut lock = SessionLock::new(backend);
        lock.lock().unwrap();
        assert_eq!(lock.handle(LockEvent::Finished), Err(LockError::Refused));
        assert_eq!(lock.state(), State::Failed);
    }

    #[test]
    fn dropping_the_lock_never_unlocks() {
        let (lock, log) = locked(vec![out(1)]);
        drop(lock);
        assert!(!log.borrow().contains(&"unlock".to_string()));
    }

    #[test]
    fn session_lock_module_has_no_library_types() {
        let source = include_str!("session_lock.rs");
        let library = concat!("gtk4_", "session_lock");
        let non_test = source.split("#[cfg(test)]").next().unwrap();
        assert!(!non_test.contains(library));
    }
}
