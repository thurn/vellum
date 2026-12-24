//! A cloud session's daemon runs only while commands need it. It ends once every admitted
//! connection has answered, including the gate clients whose verb processes still call the host
//! between requests. Admission and the decision to close share the same lock.
//!
//! The daemon outlives the commands it serves, and so does a landing ([`OUTLIVES_ITS_CLIENT`]).
//! Any other verb is stopped when its client goes away ([`follow_client`]), as it was when it
//! ran in the client's own process: a worker that ends an `ignite check` wants the cores back.

use std::io::{self, BufRead as _, BufReader};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::Duration;

use ignite_core::ids::Handle;
use ignite_core::protocol::client::{Exit, Reply, Request};
use ignite_os::ipc::{Ipc as _, Listener, Stream};

use super::{CallerProbe, Cut, REQUEST_TIMEOUT, Server, Starting, exchange_on, serve_connections};
use crate::handles::{Waited, lock};

/// Asked before sending a command, so a caller racing socket shutdown knows it can retry even
/// if its connection closes before the listener reads it. Host calls keep their existing wire
/// format and share the lifetime of their gate's waiting connection.
pub(super) const ADMISSION: &str = "cloud-admission\n";

/// The field of a refusal's JSON that says no daemon admitted the request.
const NOT_ADMITTED: &str = "not_admitted";

/// Whether `reply` says that no daemon admitted the request, so nothing was started for it. Its
/// handle is that of the client's verb when the daemon that served the verb died: the client
/// was then waiting on the handle again.
pub fn is_not_admitted(reply: &Reply) -> bool {
    reply
        .json
        .as_ref()
        .is_some_and(|json| json[NOT_ADMITTED] == true)
}

/// Answers the owning command's `request` and nobody else's, holding `listener` meanwhile so
/// that no second daemon starts. A client that connects waits until this process ends, is then
/// refused, and starts a daemon of its own.
///
/// The `Stop` hook's `turn-ended` runs this way, because the hook ends it after 50 seconds. It
/// used to serve other clients. When a worker started `ignite check` in the background and ended
/// its turn, the hook's command could open the socket first. The check then ran in the hook's
/// process and died with it 50 seconds later, as "the cloud daemon did not accept `ignite wait`".
pub fn serve_alone(server: &Server, listener: Box<dyn Listener>, request: &Request) -> Reply {
    let reply = server.handle(request);
    drop(listener);
    reply
}

/// Serves `listener`, calls `ready` once it does, and returns when every admitted connection has
/// been answered. A daemon that no client reaches within [`FIRST_CLIENT`] ends too.
pub fn serve_cloud(
    server: Arc<Server>,
    socket: &str,
    listener: Box<dyn Listener>,
    ready: impl FnOnce(),
) -> io::Result<()> {
    let serving = CloudListener::start(server, listener)?;
    ready();
    serving.wait_for_a_client(FIRST_CLIENT);
    serving.owner_finished();
    serving.stop_when_idle(socket);
    Ok(())
}

/// How long a new daemon waits for the command that started it to connect.
const FIRST_CLIENT: Duration = Duration::from_secs(30);

/// The verb that goes on when its client has gone. The shell of a container ends every command
/// after two hours, and a landing can wait longer than that for the integration branch's lease.
/// The session's next `ignite land` joins it.
const OUTLIVES_ITS_CLIENT: &str = "land";

/// How often a verb's client is looked at.
const CLIENT_POLL: Duration = if cfg!(test) {
    Duration::from_millis(5)
} else {
    Duration::from_secs(1)
};

/// Stops the verb `verb` of `handle` once its client has `gone`, unless it finishes first or
/// outlives its client. The next command of the session says that it was cut off.
pub(super) fn follow_client(server: &Arc<Server>, verb: &str, handle: &Handle, gone: CallerProbe) {
    if verb == OUTLIVES_ITS_CLIENT {
        return;
    }
    let (server, followed) = (Arc::downgrade(server), handle.clone());
    let spawned = std::thread::Builder::new()
        .name(format!("ignite-client-{handle}"))
        .spawn(move || {
            while let Some(server) = server.upgrade() {
                if !matches!(
                    server.handles().wait_for(&followed, CLIENT_POLL, None),
                    Waited::Running(_)
                ) {
                    return;
                }
                if gone() {
                    server.cut_off(&followed);
                    return;
                }
            }
        });
    if let Err(error) = spawned {
        eprintln!("ignite: cannot follow the client of {handle}: {error}");
    }
}

impl Server {
    /// Stops the verb of `handle`, whose client in a cloud session has gone, and notes it for
    /// the session's next command (see [`crate::cloud_interrupted`]).
    fn cut_off(&self, handle: &Handle) {
        let shared = self.shared();
        if let Some(db) = &shared.db {
            let conn = lock(db);
            if let Ok(Some((verb, request))) = crate::handles::running_request(&conn, handle) {
                crate::cloud_interrupted::note(&shared.home, &conn, handle, &verb, &request.args);
            }
        }
        eprintln!("ignite: {handle} is stopped, because the command that asked for it has ended");
        self.stop_internal(handle);
    }
}

/// Sends a cloud command after the listener admits it, with the same reply and reattachment
/// protocol as a fleet command. A failure before admission is a refusal with a safe retry.
pub fn exchange_cloud(
    socket: &str,
    req: &Request,
    progress: Option<&mut dyn FnMut(&str)>,
) -> Result<Reply, Cut> {
    let stream = match connect_admitted(socket) {
        Ok(stream) => stream,
        Err(error) => {
            let text = format!(
                "refused  the cloud daemon did not accept `ignite {}`: {error}\n\
                 next     retry the same command",
                req.verb
            );
            return Ok(Reply {
                json: Some(serde_json::json!({ NOT_ADMITTED: true })),
                handle: (req.verb == "wait")
                    .then(|| Handle::new(req.args.first()?.as_str()).ok())
                    .flatten(),
                ..Reply::text(Exit::Unreachable, text)
            });
        }
    };
    exchange_on(stream, req, progress)
}

fn connect_admitted(socket: &str) -> io::Result<Box<dyn Stream>> {
    let mut stream = ignite_os::Native.connect(socket)?;
    stream.set_read_timeout(Some(REQUEST_TIMEOUT))?;
    stream.write_all(ADMISSION.as_bytes())?;
    let mut response = String::new();
    BufReader::new(&mut stream).read_line(&mut response)?;
    if response != ADMISSION {
        return Err(io::Error::new(
            io::ErrorKind::ConnectionRefused,
            "the listener closed or did not acknowledge admission",
        ));
    }
    stream.set_read_timeout(None)?;
    Ok(stream)
}

pub(in crate::server) struct CloudListener {
    requests: Arc<CloudRequests>,
    thread: JoinHandle<io::Result<()>>,
}

impl CloudListener {
    pub(in crate::server) fn start(
        server: Arc<Server>,
        listener: Box<dyn Listener>,
    ) -> io::Result<Self> {
        // The daemon itself counts as one connection until it calls `owner_finished`, so that
        // admission stays open before the first request.
        let requests = Arc::new(CloudRequests {
            active: Mutex::new(Active {
                count: 1,
                admitted: false,
            }),
            changed: Condvar::new(),
        });
        let accepting = requests.clone();
        let thread = std::thread::Builder::new()
            .name("ignite-cloud-listener".to_owned())
            .spawn(move || {
                let starting = Starting::serving(server);
                serve_connections(&starting, listener.as_ref(), Some(&accepting))
            })?;
        Ok(Self { requests, thread })
    }

    pub(in crate::server) fn owner_finished(&self) {
        self.requests.finished();
    }

    /// Returns once a client has been admitted, or after `limit`.
    fn wait_for_a_client(&self, limit: Duration) {
        let admitted = self.requests.changed.wait_timeout_while(
            lock(&self.requests.active),
            limit,
            |active| !active.admitted,
        );
        drop(admitted.unwrap_or_else(PoisonError::into_inner));
    }

    pub(in crate::server) fn wait_for_idle(&self) {
        let idle = self
            .requests
            .changed
            .wait_while(lock(&self.requests.active), |active| active.count != 0);
        drop(idle.unwrap_or_else(PoisonError::into_inner));
    }

    pub(in crate::server) fn stop_when_idle(self, socket: &str) {
        self.wait_for_idle();
        // Wake accept if nobody else has connected since the last admitted reply.
        let _ = ignite_os::Native.connect(socket);
        let _ = self.thread.join();
    }
}

pub(super) struct CloudRequests {
    active: Mutex<Active>,
    changed: Condvar,
}

struct Active {
    /// Zero closes admission permanently for this listener.
    count: usize,
    /// Whether a client has ever been admitted.
    admitted: bool,
}

impl CloudRequests {
    pub(super) fn closed(&self) -> bool {
        lock(&self.active).count == 0
    }

    pub(super) fn admit(self: &Arc<Self>) -> Option<ActiveRequest> {
        let mut active = lock(&self.active);
        if active.count == 0 {
            return None;
        }
        active.count += 1;
        active.admitted = true;
        self.changed.notify_all();
        Some(ActiveRequest(self.clone()))
    }

    fn finished(&self) {
        let mut active = lock(&self.active);
        active.count -= 1;
        if active.count == 0 {
            self.changed.notify_all();
        }
    }
}

pub(super) struct ActiveRequest(Arc<CloudRequests>);

impl Drop for ActiveRequest {
    fn drop(&mut self) {
        self.0.finished();
    }
}
