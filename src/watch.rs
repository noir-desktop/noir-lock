//! Observer for the `--watch` flag: listens to logind and spawns the lock
//! before suspend. No GTK and no instance lock here; the child process
//! owns both. Only a `glib::MainLoop` runs on the main thread, plus one
//! short-lived reader thread per lock child.

use std::cell::RefCell;
use std::io::{BufRead, BufReader};
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::rc::Rc;

use gio::prelude::*;
use gtk4::glib;

use super::session_lock::LockError;
use super::watcher::{Action, Event, Watcher};

const MANAGER_PATH: &str = "/org/freedesktop/login1";
const MANAGER_BUS: &str = "org.freedesktop.login1";
const MANAGER_IFACE: &str = "org.freedesktop.login1.Manager";
const SESSION_IFACE: &str = "org.freedesktop.login1.Session";

thread_local! {
    /// The observer state of this process. Set once by `run()` and read by
    /// the closures the lock-reader thread hops onto the main thread with
    /// `MainContext::invoke` (the hop needs a `Send` closure, while the
    /// state itself never leaves the main thread). One process runs one
    /// observer: lock children get `--notify-locked`, never `--watch`.
    static OBSERVER: RefCell<Option<Rc<RefCell<Shared>>>> = const { RefCell::new(None) };
}

/// Shared observer state, always touched on the main thread.
struct Shared {
    watcher: Watcher,
    connection: gio::DBusConnection,
    inhibitor: Option<gio::UnixFDList>,
    release_timer: Option<glib::SourceId>,
    lock_subscription: Option<gio::SignalSubscription>,
    sleep_subscription: Option<gio::SignalSubscription>,
}

pub fn run() -> Result<(), LockError> {
    let connection = gio::bus_get_sync(gio::BusType::System, gio::Cancellable::NONE)
        .map_err(|error| LockError::Backend(format!("could not open the system bus: {error}")))?;
    let session_path = session_path(&connection)?;
    let shared = Rc::new(RefCell::new(Shared {
        watcher: Watcher::new(),
        connection: connection.clone(),
        inhibitor: None,
        release_timer: None,
        lock_subscription: None,
        sleep_subscription: None,
    }));

    let lock_state = Rc::clone(&shared);
    let lock_subscription = connection.subscribe_to_signal(
        Some(MANAGER_BUS),
        Some(SESSION_IFACE),
        Some("Lock"),
        Some(&session_path),
        None,
        gio::DBusSignalFlags::NONE,
        move |_| dispatch(&lock_state, Event::LockSignal),
    );
    shared.borrow_mut().lock_subscription = Some(lock_subscription);

    let sleep_state = Rc::clone(&shared);
    let sleep_subscription = connection.subscribe_to_signal(
        Some(MANAGER_BUS),
        Some(MANAGER_IFACE),
        Some("PrepareForSleep"),
        Some(MANAGER_PATH),
        None,
        gio::DBusSignalFlags::NONE,
        move |signal| {
            let parameters = signal.parameters;
            if parameters.n_children() != 1 {
                eprintln!("watch: ignoring malformed PrepareForSleep signal");
                return;
            }
            match parameters.child_value(0).get::<bool>() {
                Some(sleeping) => dispatch(&sleep_state, Event::PrepareForSleep(sleeping)),
                None => eprintln!("watch: ignoring malformed PrepareForSleep signal"),
            }
        },
    );
    shared.borrow_mut().sleep_subscription = Some(sleep_subscription);

    OBSERVER.with(|observer| *observer.borrow_mut() = Some(Rc::clone(&shared)));
    dispatch(&shared, Event::Started);
    glib::MainLoop::new(None, false).run();
    Ok(())
}

/// Asks logind for the object path of this session (`auto` only resolves in
/// method calls; the `Lock` signal arrives on the real session path).
fn session_path(connection: &gio::DBusConnection) -> Result<String, LockError> {
    let reply = connection
        .call_sync(
            Some(MANAGER_BUS),
            MANAGER_PATH,
            MANAGER_IFACE,
            "GetSession",
            Some(&("auto",).to_variant()),
            None,
            gio::DBusCallFlags::NONE,
            -1,
            gio::Cancellable::NONE,
        )
        .map_err(|error| LockError::Backend(format!("could not find the session: {error}")))?;
    if reply.n_children() != 1 {
        return Err(LockError::Backend("logind returned no session path".into()));
    }
    reply
        .child_value(0)
        .str()
        .map(str::to_owned)
        .ok_or_else(|| LockError::Backend("logind returned no session path".into()))
}

fn dispatch(shared: &Rc<RefCell<Shared>>, event: Event) {
    let actions = shared.borrow_mut().watcher.handle(event);
    for action in actions {
        apply(shared, action);
    }
}

/// Hops a reader-thread event onto the main thread. The closure only carries
/// the event, so it stays `Send`; the state is picked up there.
fn notify(event: Event, context: &glib::MainContext) {
    context.invoke(move || {
        let shared = OBSERVER.with(|observer| observer.borrow().clone());
        if let Some(shared) = shared {
            dispatch(&shared, event);
        }
    });
}

fn apply(shared: &Rc<RefCell<Shared>>, action: Action) {
    match action {
        Action::SpawnLock => spawn_child(shared),
        Action::TakeInhibitor => take_inhibitor(shared),
        Action::ReleaseInhibitor => {
            shared.borrow_mut().inhibitor = None;
        }
        Action::StartReleaseTimer => {
            if let Some(previous) = shared.borrow_mut().release_timer.take() {
                previous.remove();
            }
            let state = Rc::clone(shared);
            let id = glib::timeout_add_seconds_local_once(2, move || {
                dispatch(&state, Event::ReleaseTimer);
            });
            shared.borrow_mut().release_timer = Some(id);
        }
        Action::CancelTimer => {
            if let Some(id) = shared.borrow_mut().release_timer.take() {
                id.remove();
            }
        }
    }
}

/// Takes a `delay` inhibitor for suspend: while the fd list is held, logind
/// waits for us before suspending. Dropping the list closes the fd and lets
/// the suspend continue, never past `InhibitDelayMaxUSec`.
fn take_inhibitor(shared: &Rc<RefCell<Shared>>) {
    let connection = shared.borrow().connection.clone();
    let parameters = (
        "sleep",
        "noir-lock",
        "Lock the session before suspend",
        "delay",
    )
        .to_variant();
    match connection.call_with_unix_fd_list_sync(
        Some(MANAGER_BUS),
        MANAGER_PATH,
        MANAGER_IFACE,
        "Inhibit",
        Some(&parameters),
        None,
        gio::DBusCallFlags::NONE,
        -1,
        None::<&gio::UnixFDList>,
        gio::Cancellable::NONE,
    ) {
        Ok((_, Some(fd_list))) => {
            shared.borrow_mut().inhibitor = Some(fd_list);
        }
        Ok((_, None)) => {
            eprintln!("watch: logind returned no inhibitor fd");
        }
        Err(error) => {
            eprintln!("watch: could not take the sleep inhibitor: {error}");
        }
    }
}

/// Spawns the lock as a child of this same binary, in its own process group
/// so stopping the observer never kills the lock. The child prints `locked`
/// to its stdout once the session is covered; a reader thread forwards that
/// line and the exit to the main thread.
fn spawn_child(shared: &Rc<RefCell<Shared>>) {
    let exe = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(error) => {
            eprintln!("watch: could not locate the lock binary: {error}");
            dispatch(shared, Event::SpawnFailed);
            return;
        }
    };
    let mut command = Command::new(exe);
    command
        .arg("--notify-locked")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .process_group(0);
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(error) => {
            eprintln!("watch: could not spawn the lock: {error}");
            dispatch(shared, Event::SpawnFailed);
            return;
        }
    };
    // The glib child watch reaps the process on the main thread, so the
    // handle is dropped here; the reader thread below only owns stdout.
    let exited_state = Rc::clone(shared);
    glib::child_watch_add_local(glib::Pid(child.id() as i32), move |_, _| {
        dispatch(&exited_state, Event::ChildExited);
    });
    let stdout = child.stdout.take();
    // `child` is not used after this: the glib watch above reaps the
    // process, and the reader thread below owns stdout.
    let context = glib::MainContext::default();
    if std::thread::Builder::new()
        .name("noir-lock-watch".into())
        .spawn(move || {
            if let Some(stdout) = stdout {
                for line in BufReader::new(stdout).lines() {
                    match line {
                        Ok(line) if line.trim() == "locked" => {
                            notify(Event::ChildLocked, &context);
                            break;
                        }
                        // Anything else is not the readiness line: keep
                        // waiting. EOF means the child is gone; the child
                        // watch above reports the exit.
                        Ok(_) => {}
                        Err(_) => break,
                    }
                }
            }
        })
        .is_err()
    {
        eprintln!("watch: could not start the lock reader thread");
        dispatch(shared, Event::SpawnFailed);
    }
}
