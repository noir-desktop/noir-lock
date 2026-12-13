//! Observer for the `--watch` flag: listens to logind and spawns the lock
//! before suspend. No GTK here, only a `glib::MainLoop`.
//!
//! The wiring lands with Task 3; this stub keeps `--watch` from starting
//! GTK or taking the instance lock before then.

use super::session_lock::LockError;

pub fn run() -> Result<(), LockError> {
    Err(LockError::Backend(
        "the logind observer is not wired yet".into(),
    ))
}
