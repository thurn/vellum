//! The desktop console socket: `$TMPDIR/vellum-console-<pid>.sock`, available in both debug and
//! release desktop builds.
//!
//! A client connects, sends one request line, and reads the reply to the end of the connection.
//! The reply's first line is `ok` or `error`, followed by the body. Accepted requests:
//!
//! - `run <command line>` — runs the command through [`ConsoleHandle`] and replies with plain text.
//! - `run-ansi <command line>` — same, replying with ANSI-colored text for terminal callers.
//! - `complete <line> <cursor>` — replies with JSON [`vellum_console::Completions`].
//! - `tree`, `png`, `do <action>`, `quit` — legacy live-socket requests handled on the frame
//!   thread so `just client live` and automated drivers keep working unchanged.
//!
//! On Unix the socket file is created with mode `0600` before being renamed into place. On Windows
//! it is created as a local `AF_UNIX` socket via `socket2` inside the per-user temp directory.

use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Write};
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
#[cfg(unix)]
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};

use app_client::Input;
#[cfg(windows)]
use socket2::{Domain, SockAddr, Socket as UnixListener, Socket as UnixStream, Type};
use vellum_host::{Drive, Inbox, spawn_named};

use super::ConsoleHandle;
use crate::live::{Answer, FrameOps};

/// A frame-thread request read by the socket listener and not yet drained by the frame thread.
enum FrameRequest {
    Tree(Sender<Answer>),
    Png(Sender<Answer>),
    Do(Drive, Sender<Answer>),
    /// Ends the run as closing the window does. The frame thread writes `ok\n` and closes the
    /// stream before setting the quit flag so the host cannot exit before the reply is sent.
    Quit(UnixStream),
}

/// Optional frame-thread bridge for legacy `tree`, `png`, `do`, and `quit` requests.
#[derive(Clone)]
struct FrameBridge {
    queue: Arc<Mutex<VecDeque<FrameRequest>>>,
    inbox: Inbox,
}

/// The folder holding console sockets: `$TMPDIR` if set, otherwise the user temp directory on
/// Windows or `/tmp` on Unix.
#[must_use]
pub fn socket_dir() -> PathBuf {
    std::env::var_os("TMPDIR").map_or_else(
        || {
            if cfg!(windows) {
                std::env::temp_dir()
            } else {
                PathBuf::from("/tmp")
            }
        },
        PathBuf::from,
    )
}

/// The console socket path for process `pid` in `dir`.
#[must_use]
pub fn socket_path(dir: &Path, pid: u32) -> PathBuf {
    dir.join(format!("vellum-console-{pid}.sock"))
}

/// Binds and listens at `path` so that the file appears only once it accepts connections and has
/// mode `0600` on Unix. Binding creates the file before `listen`, so we bind a staging name,
/// restrict its permissions to `0600`, and rename it into place.
#[cfg(unix)]
fn listen(path: &Path) -> std::io::Result<UnixListener> {
    let mut staging = path.as_os_str().to_owned();
    staging.push(".binding");
    let staging = PathBuf::from(staging);
    let _ = std::fs::remove_file(&staging);
    let listener = UnixListener::bind(&staging)?;
    if let Err(error) = std::fs::set_permissions(&staging, std::fs::Permissions::from_mode(0o600)) {
        let _ = std::fs::remove_file(&staging);
        return Err(error);
    }
    if let Err(error) = std::fs::rename(&staging, path) {
        let _ = std::fs::remove_file(&staging);
        return Err(error);
    }
    Ok(listener)
}

#[cfg(windows)]
fn listen(path: &Path) -> std::io::Result<UnixListener> {
    let socket = UnixListener::new(Domain::UNIX, Type::STREAM, None)?;
    socket.bind(&SockAddr::unix(path)?)?;
    socket.listen(8)?;
    Ok(socket)
}

/// The console socket listener and its frame-thread request queue.
pub struct ConsoleSocket {
    path: PathBuf,
    queue: Arc<Mutex<VecDeque<FrameRequest>>>,
    shutdown: Arc<AtomicBool>,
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
        let path = socket_path(dir, pid);
        // Remove any stale socket left by a previous process with the same id.
        let _ = std::fs::remove_file(&path);
        let listener = listen(&path)
            .map_err(|error| format!("the console socket {}: {error}", path.display()))?;
        let shutdown = Arc::new(AtomicBool::new(false));
        let stop = Arc::clone(&shutdown);
        let _ = spawn_named("console socket", move || {
            loop {
                let Ok((stream, _)) = listener.accept() else {
                    if stop.load(Ordering::Acquire) {
                        break;
                    }
                    continue;
                };
                if stop.load(Ordering::Acquire) {
                    break;
                }
                let console = console.clone();
                let bridge = bridge.clone();
                // One thread per connection so a slow request never blocks another.
                let _ = spawn_named("console connection", move || {
                    serve(stream, &console, bridge.as_ref());
                });
            }
        });
        Ok(Self {
            path,
            queue,
            shutdown,
            quit: false,
        })
    }

    /// The path of this socket on disk.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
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
        #[cfg(unix)]
        let _ = UnixStream::connect(&self.path);
        #[cfg(windows)]
        if let Ok(sock) = UnixStream::new(Domain::UNIX, Type::STREAM, None)
            && let Ok(addr) = SockAddr::unix(&self.path)
        {
            let _ = sock.connect(&addr);
        }
        let _ = std::fs::remove_file(&self.path);
    }
}

/// Reads one request line from `stream`, dispatches it, and writes the reply.
fn serve(stream: UnixStream, console: &ConsoleHandle, bridge: Option<&FrameBridge>) {
    let mut line = String::new();
    if BufReader::new(&stream).read_line(&mut line).is_err() {
        return;
    }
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

    if let Some(cmd) = strip_verb(trimmed, "run") {
        let reply = console.run(cmd);
        let answer = if reply.ok {
            Ok(reply.to_plain_text())
        } else {
            Err(reply.to_plain_text())
        };
        return respond(stream, &answer);
    }

    if let Some(cmd) = strip_verb(trimmed, "run-ansi") {
        let reply = console.run(cmd);
        let answer = if reply.ok {
            Ok(reply.to_ansi())
        } else {
            Err(reply.to_ansi())
        };
        return respond(stream, &answer);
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
    if let Ok(mut queue) = bridge.queue.lock() {
        queue.push_back(request);
    }
    if !bridge.inbox.send(Input::Nudge) {
        return respond(stream, &Err("the app has ended".to_owned()));
    }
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

fn respond(mut stream: UnixStream, answer: &Answer) {
    let text = match answer {
        Ok(body) => format!("ok\n{body}"),
        Err(why) => format!("error\n{why}"),
    };
    let _ = stream.write_all(text.as_bytes());
}
