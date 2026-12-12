use gtk4::glib;
use noir_lock::cli::{Cli, USAGE, parse_args};
use noir_lock::gtk_backend::GtkBackend;
use noir_lock::instance_lock::{self, Acquire};
use noir_lock::session_lock::{LockError, SessionLock, State};
use std::cell::Cell;
use std::process::ExitCode;
use std::rc::Rc;
use std::time::{Duration, Instant};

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
    let (backend, events) = GtkBackend::new(cli.monitor)?;
    let mut lock = SessionLock::new(backend);
    lock.lock()?;

    let context = glib::MainContext::default();
    let timer_elapsed = Rc::new(Cell::new(false));
    let mut unlock_after = cli.unlock_after;
    loop {
        while let Some(event) = events.next_event() {
            lock.handle(event)?;
        }
        if lock.state() == State::Unlocked {
            return Ok(());
        }
        if timer_elapsed.replace(false) {
            lock.unlock()?;
            continue;
        }
        if lock.state() == State::Locked
            && let Some(seconds) = unlock_after.take()
        {
            let elapsed = timer_elapsed.clone();
            let deadline = Instant::now() + Duration::from_secs(u64::from(seconds));
            glib::timeout_add_seconds_local_once(seconds, move || {
                let remaining = deadline.saturating_duration_since(Instant::now());
                if remaining.is_zero() {
                    elapsed.set(true);
                } else {
                    // GLib coalesces second-based timeouts and may fire early.
                    glib::timeout_add_local_once(remaining + Duration::from_millis(1), move || {
                        elapsed.set(true);
                    });
                }
            });
        }
        context.iteration(true);
    }
}
