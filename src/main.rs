use gtk4::{glib, prelude::*};
use noir_lock::assets::Assets;
use noir_lock::auth::{AuthOutcome, Authenticator, Password};
use noir_lock::auth_controller::{Action, AuthController, Submit};
use noir_lock::cli::{Cli, USAGE, parse_args};
use noir_lock::config;
use noir_lock::field_view::view_for;
use noir_lock::gtk_backend::GtkBackend;
use noir_lock::instance_lock::{self, Acquire};
use noir_lock::monitor::resolve_monitor;
use noir_lock::motion;
use noir_lock::pam_authenticator::PamAuthenticator;
use noir_lock::password_field::PasswordField;
use noir_lock::session_lock::{LockError, SessionLock, State};
use noir_lock::watch;
use std::cell::{Cell, RefCell};
use std::panic::{self, AssertUnwindSafe};
use std::process::ExitCode;
use std::rc::Rc;
use std::sync::mpsc;
use std::thread;

fn main() -> ExitCode {
    let args: Result<Vec<_>, _> = std::env::args_os()
        .skip(1)
        .map(|arg| arg.into_string())
        .collect();
    let cli = match args
        .as_deref()
        .map_err(|_| "arguments must be valid UTF-8".to_string())
        .and_then(|args| parse_args(args).map_err(|error| error.to_string()))
    {
        Ok(cli) => cli,
        Err(error) => {
            eprintln!("error: {error}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    if cli.help {
        println!("{USAGE}");
    } else if cli.version {
        println!("noir-lock {}", env!("CARGO_PKG_VERSION"));
    } else if let Err(error) = run(cli) {
        eprintln!("error: {error}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn run(cli: Cli) -> Result<(), LockError> {
    if cli.watch {
        return watch::run();
    }
    let _instance_guard = match instance_lock::default_path() {
        Some(path) => match instance_lock::acquire_at(&path) {
            Ok(Acquire::Acquired(guard)) => Some(guard),
            Ok(Acquire::AlreadyRunning) => return Ok(()),
            Err(error) => {
                eprintln!("warning: could not acquire the instance guard: {error}");
                None
            }
        },
        None => {
            eprintln!("warning: no valid XDG_RUNTIME_DIR; continuing without the instance guard");
            None
        }
    };

    gtk4::init()
        .map_err(|error| LockError::Backend(format!("could not initialize GTK: {error}")))?;
    let context = glib::MainContext::default();
    // Keep the context owned by GTK's thread so invoke never runs on the worker.
    let _context_guard = context.acquire().map_err(|error| {
        LockError::Backend(format!("could not acquire the GTK main context: {error}"))
    })?;
    let field = Rc::new(PasswordField::new());
    field.widget().set_sensitive(false);
    let config = config::load();
    let monitor = resolve_monitor(cli.monitor, config.monitor.clone());
    let assets = Assets::new(config);
    let durations = motion::durations(motion::animations_enabled());
    let (backend, events) =
        GtkBackend::new(monitor, Rc::clone(&field), Rc::clone(&assets), durations)?;
    let mut lock = SessionLock::new(backend);
    lock.lock()?;
    assets.load_in_background();

    let controller = Rc::new(RefCell::new(AuthController::new()));
    let (results_tx, results_rx) = mpsc::channel();
    let worker_context = context.clone();
    let field_weak = Rc::downgrade(&field);
    let submit_controller = Rc::clone(&controller);
    field.connect_submit(move |password| {
        let Some(field) = field_weak.upgrade() else {
            return;
        };
        let submit = submit_controller.borrow_mut().submit_password(password);
        field.apply(&view_for(submit_controller.borrow().state()));
        if let Submit::Start(password) = submit {
            let context = worker_context.clone();
            let tx = results_tx.clone();
            let spawned = thread::Builder::new()
                .name("noir-lock-pam".into())
                .spawn(move || {
                    let result = authenticate(PamAuthenticator, password);
                    context.invoke(move || {
                        let _ = tx.send(result);
                    });
                });
            if let Err(error) = spawned {
                let _ = results_tx.send(AuthOutcome::Failed(format!(
                    "could not start authentication worker: {error}"
                )));
            }
        }
    });

    // Set by a one-shot timer after the exit fade; the loop below then
    // releases the session on the GTK thread that owns it.
    let exit_pending = Rc::new(Cell::new(false));
    // Set once `--notify-locked` prints, so the observer sees one line.
    let mut notified = false;
    loop {
        while let Some(event) = events.next_event() {
            let previous = lock.state();
            lock.handle(event)?;
            if previous == State::Locking && lock.state() == State::Locked {
                field.widget().set_sensitive(true);
                field.focus();
                if cli.notify_locked && !notified {
                    notified = true;
                    println!("locked");
                    // The observer reads a pipe, where stdout is block
                    // buffered: flush so the line arrives right away. A dead
                    // reader must never unlock the session, so ignore errors.
                    let _ = std::io::Write::flush(&mut std::io::stdout());
                }
            }
        }
        if exit_pending.take() {
            lock.unlock()?;
        }
        if lock.state() == State::Unlocked {
            return Ok(());
        }
        if let Ok(result) = results_rx.try_recv() {
            let action = controller.borrow_mut().finish(result);
            match action {
                Some(Action::Unlock) => {
                    lock.begin_exit();
                    if durations.exit_ms == 0 {
                        lock.unlock()?;
                    } else {
                        let pending = Rc::clone(&exit_pending);
                        glib::timeout_add_local_once(
                            std::time::Duration::from_millis(durations.exit_ms.into()),
                            move || pending.set(true),
                        );
                    }
                    continue;
                }
                Some(Action::ShowFailed(reason)) => eprintln!("error: {reason}"),
                _ => {}
            }
            field.apply(&view_for(controller.borrow().state()));
        }
        context.iteration(true);
    }
}

fn authenticate(mut authenticator: impl Authenticator, password: Password) -> AuthOutcome {
    panic::catch_unwind(AssertUnwindSafe(|| authenticator.authenticate(password))).unwrap_or_else(
        |_| AuthOutcome::Failed("authentication worker stopped unexpectedly".into()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Panics;

    impl Authenticator for Panics {
        fn authenticate(&mut self, _: Password) -> AuthOutcome {
            panic!("worker test fixture");
        }
    }

    #[test]
    fn a_panicking_worker_returns_a_fixed_failure() {
        assert_eq!(
            authenticate(Panics, Password::new("unit-test-fixture")),
            AuthOutcome::Failed("authentication worker stopped unexpectedly".into())
        );
    }
}
