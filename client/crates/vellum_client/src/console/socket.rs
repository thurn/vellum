//! The desktop console socket: `$TMPDIR/vellum-console-<pid>.sock`, available in both debug and
//! release desktop builds.
//!
//! A client connects, sends one request line, and reads the reply to the end of the connection.
//! The reply's first line is `ok` or `error`, followed by the body. Accepted requests:
//!
//! - `run <command line>` — runs the command through [`ConsoleHandle`] and replies with plain text.
//! - `run-ansi <command line>` — same, replying with ANSI-colored text for terminal callers.
//! - `complete <line> <cursor>` — replies with JSON [`vellum_console::Completions`].
//! - `edit <session> <json key>` — updates a terminal line editor and returns its display as JSON.
//! - `tree`, `png`, `do <action>`, `quit` — legacy live-socket requests handled on the frame
//!   thread so `just client live` and automated drivers keep working unchanged.
//!
//! On Unix the socket file is created with mode `0600` before being renamed into place. On Windows
//! the listener creates a local named pipe restricted to the process user.

pub(super) mod editor;
#[cfg(windows)]
mod windows;

use std::collections::{BTreeSet, VecDeque};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::Shutdown;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
#[cfg(unix)]
use std::os::unix::net::{UnixListener, UnixStream as Stream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use app_client::Input;
use vellum_host::{Drive, Inbox, spawn_named};
#[cfg(windows)]
use windows::{Stream, listen, wake};

use super::ConsoleHandle;
use crate::live::{Answer, FrameOps};

/// Maximum number of concurrent console socket connection threads.
pub const MAX_CONCURRENT_CONNECTIONS: usize = 32;

/// Maximum accepted request line length in bytes (including the trailing newline).
const MAX_REQUEST_LINE_BYTES: usize = 65_536;

/// Read and write timeout applied to each accepted console socket connection.
const IO_TIMEOUT: Duration = Duration::from_secs(10);

/// Short write timeout used when rejecting a connection over the concurrency cap.
const REJECT_TIMEOUT: Duration = Duration::from_millis(500);

/// RAII permit tracking one active console socket connection thread.
struct ConnectionPermit(Arc<AtomicUsize>);

impl ConnectionPermit {
    fn try_acquire(active: &Arc<AtomicUsize>, limit: usize) -> Option<Self> {
        let mut current = active.load(Ordering::Acquire);
        loop {
            if current >= limit {
                return None;
            }
            match active.compare_exchange_weak(
                current,
                current + 1,
                Ordering::AcqRel,
                Ordering::Acquire,
            ) {
                Ok(_) => return Some(Self(Arc::clone(active))),
                Err(actual) => current = actual,
            }
        }
    }
}

impl Drop for ConnectionPermit {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Release);
    }
}

/// A frame-thread request read by the socket listener and not yet drained by the frame thread.
enum FrameRequest {
    Tree(Sender<Answer>),
    Png(Sender<Answer>),
    Do(Drive, Sender<Answer>),
    /// Ends the run as closing the window does. The frame thread writes `ok\n` and closes the
    /// stream before setting the quit flag so the host cannot exit before the reply is sent.
    Quit(Stream),
}

/// Optional frame-thread bridge for legacy `tree`, `png`, `do`, and `quit` requests.
#[derive(Clone)]
struct FrameBridge {
    queue: Arc<Mutex<VecDeque<FrameRequest>>>,
    inbox: Inbox,
}

/// The Unix temporary directory or the Windows named pipe namespace.
#[must_use]
pub fn socket_dir() -> PathBuf {
    #[cfg(windows)]
    return windows::directory();
    #[cfg(unix)]
    std::env::var_os("TMPDIR")
        .filter(|s| !s.is_empty())
        .map_or_else(|| PathBuf::from("/tmp"), PathBuf::from)
}

/// The console endpoint for process `pid`.
#[must_use]
pub fn socket_path(dir: &Path, pid: u32) -> PathBuf {
    dir.join(format!("vellum-console-{pid}.sock"))
}

/// Bind inside a private directory so even a permissive umask cannot expose the
/// listener before chmod. The final name appears only after listen succeeds.
#[cfg(unix)]
fn listen(path: &Path) -> std::io::Result<impl FnMut() -> std::io::Result<Stream> + use<>> {
    use std::hash::{BuildHasher, RandomState};
    use std::os::unix::fs::DirBuilderExt;

    let nonce = RandomState::new().hash_one(path);
    let dir = path.with_file_name(format!(".v{nonce:x}"));
    std::fs::DirBuilder::new().mode(0o700).create(&dir)?;
    let staging = dir.join("s");
    let result = (|| {
        let listener = UnixListener::bind(&staging)?;
        std::fs::set_permissions(&staging, std::fs::Permissions::from_mode(0o600))?;
        std::fs::rename(&staging, path)?;
        Ok(move || listener.accept().map(|(stream, _)| stream))
    })();
    let _ = std::fs::remove_file(&staging);
    let _ = std::fs::remove_dir(dir);
    result
}

#[cfg(unix)]
fn wake(path: &Path) -> std::io::Result<()> {
    let connected = Stream::connect(path);
    std::fs::remove_file(path)?;
    connected.map(drop)
}

/// Shutdown connects to the listener by name. If two clients bind the same name, the other
/// listener can accept the wake and the closing client waits forever. Unix can replace a live
/// socket by renaming over it, and Wine can allow two first instances of a named pipe.
static LISTENING: Mutex<BTreeSet<PathBuf>> = Mutex::new(BTreeSet::new());

/// Keep the name reserved until the listener has stopped, including while it is waking up.
struct ListenerPath(PathBuf);

impl ListenerPath {
    fn claim(path: PathBuf) -> Result<Self, String> {
        let mut paths = LISTENING
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if !paths.insert(path.clone()) {
            return Err(format!(
                "the console socket {} is already open",
                path.display()
            ));
        }
        Ok(Self(path))
    }
}

impl Drop for ListenerPath {
    fn drop(&mut self) {
        LISTENING
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(&self.0);
    }
}

/// The console socket listener and its frame-thread request queue.
pub struct ConsoleSocket {
    path: ListenerPath,
    queue: Arc<Mutex<VecDeque<FrameRequest>>>,
    shutdown: Arc<AtomicBool>,
    listener: Option<vellum_host::Handle<()>>,
    /// Whether the frame thread has handled a `quit` request.
    quit: bool,
}

impl ConsoleSocket {
    /// Starts listening on the console socket for `pid` in `dir`. `run` and `complete` requests
    /// are served directly through `console`; legacy `tree`, `png`, `do`, and `quit` requests
    /// wake the frame thread through `inbox`.
    ///
    /// # Errors
    ///
    /// Returns an error string when the socket or its listener thread cannot be created.
    pub fn start(
        dir: &Path,
        pid: u32,
        console: ConsoleHandle,
        inbox: Inbox,
    ) -> Result<Self, String> {
        let queue = Arc::new(Mutex::new(VecDeque::new()));
        let bridge = FrameBridge {
            queue: Arc::clone(&queue),
            inbox,
        };
        Self::spawn(dir, pid, console, Some(bridge), queue)
    }

    /// Starts listening on the console socket for `pid` in `dir` with no attached frame thread
    /// (for headless service tests). `run` and `complete` work normally; `tree`, `png`, `do`,
    /// and `quit` return an error.
    ///
    /// # Errors
    ///
    /// Returns an error string when the socket or its listener thread cannot be created.
    pub fn start_service_only(
        dir: &Path,
        pid: u32,
        console: ConsoleHandle,
    ) -> Result<Self, String> {
        let queue = Arc::new(Mutex::new(VecDeque::new()));
        Self::spawn(dir, pid, console, None, queue)
    }

    fn spawn(
        dir: &Path,
        pid: u32,
        console: ConsoleHandle,
        bridge: Option<FrameBridge>,
        queue: Arc<Mutex<VecDeque<FrameRequest>>>,
    ) -> Result<Self, String> {
        // Cargo can run a windowless app and a service test in the same process.
        let path = if bridge.is_some() {
            socket_path(dir, pid)
        } else {
            dir.join(format!("vellum-service-{pid}.sock"))
        };
        let path = ListenerPath::claim(path)?;
        let mut accept = listen(&path.0)
            .map_err(|error| format!("the console socket {}: {error}", path.0.display()))?;
        let shutdown = Arc::new(AtomicBool::new(false));
        let stop = Arc::clone(&shutdown);
        let active = Arc::new(AtomicUsize::new(0));
        let listener = spawn_named("console socket", move || {
            while !stop.load(Ordering::Acquire) {
                let stream = match accept() {
                    Ok(stream) => stream,
                    Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
                    Err(error) => {
                        eprintln!("vellum: console connection: {error}");
                        break;
                    }
                };
                if stop.load(Ordering::Acquire) {
                    break;
                }
                let Some(permit) =
                    ConnectionPermit::try_acquire(&active, MAX_CONCURRENT_CONNECTIONS)
                else {
                    let _ = stream.set_write_timeout(Some(REJECT_TIMEOUT));
                    respond_and_drain(
                        stream,
                        &Err("too many concurrent console connections".to_owned()),
                        Duration::from_millis(20),
                        4096,
                    );
                    continue;
                };
                let console = console.clone();
                let bridge = bridge.clone();
                // One thread per connection so a slow request never blocks another.
                let _ = spawn_named("console connection", move || {
                    let _permit = permit;
                    serve(stream, &console, bridge);
                });
            }
        });
        Ok(Self {
            path,
            queue,
            shutdown,
            listener: Some(listener),
            quit: false,
        })
    }

    /// The path of this socket on disk.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path.0
    }

    /// Whether the frame thread has a queued legacy request (`tree`, `png`, `do`, or `quit`).
    #[must_use]
    pub fn has_work(&self) -> bool {
        !self.queue.lock().is_ok_and(|queue| queue.is_empty())
    }

    /// Moves queued legacy requests into `ops` and handles any `quit` request.
    pub fn drain_into(&mut self, ops: &mut FrameOps) {
        let taken: Vec<FrameRequest> = self
            .queue
            .lock()
            .map(|mut queue| queue.drain(..).collect())
            .unwrap_or_default();
        for request in taken {
            match request {
                FrameRequest::Tree(reply) => ops.request_tree(reply),
                FrameRequest::Png(reply) => ops.request_png(reply),
                FrameRequest::Do(script, reply) => ops.request_do(script, reply),
                FrameRequest::Quit(stream) => {
                    respond(stream, &Ok(String::new()));
                    self.quit = true;
                }
            }
        }
    }

    /// Whether a `quit` request asked the run to end.
    #[must_use]
    pub fn quit(&self) -> bool {
        self.quit
    }
}

impl Drop for ConsoleSocket {
    fn drop(&mut self) {
        self.shutdown.store(true, Ordering::Release);
        // Wake the listener thread out of `accept()` so it exits and drops its handle.
        if wake(&self.path.0).is_ok()
            && let Some(listener) = self.listener.take()
        {
            let _ = listener.join();
        }
    }
}

/// Reads one request line from `stream`, dispatches it, and writes the reply.
fn serve(mut stream: Stream, console: &ConsoleHandle, bridge: Option<FrameBridge>) {
    let timeout = Some(IO_TIMEOUT);
    let _ = stream.set_read_timeout(timeout);
    let _ = stream.set_write_timeout(timeout);
    let mut buf = Vec::new();
    if BufReader::new(&mut stream)
        .take(MAX_REQUEST_LINE_BYTES as u64)
        .read_until(b'\n', &mut buf)
        .is_err()
    {
        return;
    }
    if !buf.ends_with(b"\n") {
        if buf.len() >= MAX_REQUEST_LINE_BYTES {
            respond_and_drain(
                stream,
                &Err("request line too long".to_owned()),
                Duration::from_millis(200),
                262_144,
            );
        }
        return;
    }
    let Ok(line) = String::from_utf8(buf) else {
        return respond(stream, &Err("request line is not valid UTF-8".to_owned()));
    };
    let line = line.trim_end_matches(['\r', '\n']);
    let trimmed = line.trim();

    if trimmed == "quit" {
        let Some(bridge) = bridge else {
            return respond(
                stream,
                &Err("no client frame thread is attached".to_owned()),
            );
        };
        if let Ok(mut queue) = bridge.queue.lock()
            && bridge.inbox.send(Input::Nudge)
        {
            queue.push_back(FrameRequest::Quit(stream));
            return;
        }
        return respond(stream, &Err("the app has ended".to_owned()));
    }

    if let Some(rest) = strip_verb(trimmed, "edit") {
        return respond(stream, &editor::edit(console, rest));
    }

    for (verb, ansi) in [("run", false), ("run-ansi", true)] {
        if let Some(cmd) = strip_verb(trimmed, verb) {
            let reply = console.run(cmd);
            let body = if ansi {
                reply.to_ansi()
            } else {
                reply.to_plain_text()
            };
            return respond(stream, &if reply.ok { Ok(body) } else { Err(body) });
        }
    }

    if let Some(rest) = strip_verb(trimmed, "complete") {
        let answer = match parse_complete(rest) {
            Ok((input, cursor)) => {
                let completions = console.complete(&input, cursor);
                serde_json::to_string(&completions)
                    .map_err(|error| format!("could not encode completions: {error}"))
            }
            Err(error) => Err(error),
        };
        return respond(stream, &answer);
    }

    let (reply, answer) = channel();
    let request = match parse_frame_request(trimmed, reply) {
        Ok(request) => request,
        Err(error) => return respond(stream, &Err(error)),
    };
    let Some(bridge) = bridge else {
        return respond(
            stream,
            &Err("no client frame thread is attached".to_owned()),
        );
    };
    if let Ok(mut queue) = bridge.queue.lock()
        && bridge.inbox.send(Input::Nudge)
    {
        queue.push_back(request);
    } else {
        return respond(stream, &Err("the app has ended".to_owned()));
    }
    // The socket opens before the renderer starts. Wait for the actual frame result.
    // Release our queue reference so shutdown drops a still-queued reply sender.
    drop(bridge);
    let answer = answer
        .recv()
        .unwrap_or_else(|_| Err("the app ended before it answered".to_owned()));
    respond(stream, &answer);
}

/// If `line` starts with `verb` followed by whitespace (or equals `verb`), returns the remainder
/// after the single separator space (preserving leading spaces in the argument if any).
fn strip_verb<'a>(line: &'a str, verb: &str) -> Option<&'a str> {
    if line == verb {
        return Some("");
    }
    line.strip_prefix(verb)
        .and_then(|rest| rest.strip_prefix(' '))
}

/// Parses the arguments of `complete <line> <cursor>`.
///
/// Accepts either a JSON-quoted string followed by the cursor byte offset (for example
/// `"rew" 3` or `"rewind " 7`) or an unquoted prefix followed by whitespace and the cursor
/// (for example `rew 3`).
fn parse_complete(rest: &str) -> Result<(String, usize), String> {
    let trimmed = rest.trim_end();
    let Some((line_part, cursor_part)) = trimmed.rsplit_once(|c: char| c.is_ascii_whitespace())
    else {
        return Err("complete expects `<line> <cursor>`".to_owned());
    };
    let cursor = cursor_part
        .parse::<usize>()
        .map_err(|_| format!("invalid cursor offset '{cursor_part}'"))?;
    let candidate = line_part.trim();
    if candidate.starts_with('"') && candidate.ends_with('"') && candidate.len() >= 2 {
        let unquoted = serde_json::from_str::<String>(candidate)
            .map_err(|error| format!("invalid quoted line in complete: {error}"))?;
        return Ok((unquoted, cursor));
    }
    Ok((line_part.to_owned(), cursor))
}

fn parse_frame_request(line: &str, reply: Sender<Answer>) -> Result<FrameRequest, String> {
    match line.split_once(' ').unwrap_or((line, "")) {
        ("tree", "") => Ok(FrameRequest::Tree(reply)),
        ("png", "") => Ok(FrameRequest::Png(reply)),
        ("do", action) if !action.trim().is_empty() => {
            Drive::parse("live", action.trim()).map(|script| FrameRequest::Do(script, reply))
        }
        _ => Err(format!(
            "'{line}' is not a request: send run <command>, complete <line> <cursor>, tree, png, do <action> or quit"
        )),
    }
}

fn respond(mut stream: Stream, answer: &Answer) {
    let text = match answer {
        Ok(body) => format!("ok\n{body}"),
        Err(why) => format!("error\n{why}"),
    };
    let _ = stream.write_all(text.as_bytes());
}

/// Writes `answer`. For Unix sockets, half-closes the write side and drains unread request bytes
/// so closing with pending input does not reset the connection before the peer reads the reply.
fn respond_and_drain(
    mut stream: Stream,
    answer: &Answer,
    drain_timeout: Duration,
    max_drain: usize,
) {
    let text = match answer {
        Ok(body) => format!("ok\n{body}"),
        Err(why) => format!("error\n{why}"),
    };
    let _ = stream.write_all(text.as_bytes());
    if stream.shutdown(Shutdown::Write).is_err() {
        return;
    }
    let _ = stream.set_read_timeout(Some(drain_timeout));
    let mut sink = [0_u8; 4096];
    let mut drained = 0usize;
    while drained < max_drain {
        match stream.read(&mut sink) {
            Ok(0) | Err(_) => break,
            Ok(n) => drained += n,
        }
    }
}
