//! The process that runs a cloud session's daemon, apart from the commands it serves.
//!
//! The shell of a container ends a background command after two hours. It sends `SIGTERM` to the
//! command and to every process below it, found by parent process ID, so a process group or a
//! session of its own protects nobody. The daemon used to run inside the first `ignite` command
//! that needed one, and every landing ran below it. From 2:41 AM to 6:03 PM Pacific on 2026-12-23
//! that limit stopped five landings none of whose checks had failed, and each lost its place in
//! the queue for the integration branch's lease and the pass it was running.
//!
//! So a command that finds no daemon runs `ignite internal cloud-daemon` ([`launch`]). That
//! process starts the daemon (`--serve`, [`serve`]) and ends as soon as the daemon listens. The
//! daemon's parent is then the container's first process, and no command's end reaches it. It
//! ends by itself once no request is left (`ignite_daemon::server::serve_cloud`).
//!
//! The daemon writes its notes to [`LOG`] in the Ignite home, and each command copies what is
//! added there meanwhile to its own standard error ([`Notes`]). It must not hold a command's
//! output open: a landing would keep `ignite status | head` waiting for hours.

use std::fs::{File, OpenOptions};
use std::io::{BufRead as _, BufReader, Read as _, Seek as _, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread::JoinHandle;
use std::time::Duration;

use ignite_core::protocol::client::{Exit, Reply};
use ignite_os::ipc::Ipc as _;
use ignite_os::proc::Processes as _;

/// The file in the Ignite home that the daemon and its verb processes write their notes to.
const LOG: &str = "cloud-daemon.log";

/// What the daemon prints once it listens.
const READY: &str = "ready";

/// How often a command copies the daemon's new notes.
const NOTES_POLL: Duration = Duration::from_millis(200);

/// Starts the session's daemon for the checkout that holds `cwd`, unless one already listens,
/// and returns once it does. `Err` is the reply that says why none started.
pub fn launch(cwd: &Path) -> Result<(), Reply> {
    let output = std::env::current_exe().and_then(|ignite| {
        Command::new(ignite)
            .args(["internal", "cloud-daemon"])
            .current_dir(cwd)
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
    });
    match output {
        Ok(output) if output.status.success() => Ok(()),
        Ok(output) => {
            let exit = output
                .status
                .code()
                .and_then(|code| u8::try_from(code).ok())
                .and_then(|code| Exit::try_from(code).ok())
                .filter(|exit| *exit != Exit::Success)
                .unwrap_or(Exit::Usage);
            let text = String::from_utf8_lossy(&output.stdout);
            let text = text.trim();
            Err(Reply::text(
                exit,
                if text.is_empty() {
                    "failed   the cloud daemon did not start"
                } else {
                    text
                },
            ))
        }
        Err(error) => Err(Reply::text(
            Exit::Usage,
            format!("failed   the cloud daemon did not start: {error}"),
        )),
    }
}

/// `ignite internal cloud-daemon`: starts the daemon and ends once it listens, which leaves the
/// daemon without a parent among the session's commands.
pub fn start(cwd: &Path) -> Reply {
    let log = home().join(LOG);
    let started = std::fs::create_dir_all(home()).and_then(|()| {
        let notes = OpenOptions::new().create(true).append(true).open(&log)?;
        let mut command = Command::new(std::env::current_exe()?);
        ignite_os::Native.detach(&mut command);
        command
            .args(["internal", "cloud-daemon", "--serve"])
            .current_dir(cwd)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(notes)
            .spawn()
    });
    let mut daemon = match started {
        Ok(daemon) => daemon,
        Err(error) => {
            return Reply::text(
                Exit::Usage,
                format!("failed   the cloud daemon did not start: {error}"),
            );
        }
    };
    let mut said = String::new();
    if let Some(out) = daemon.stdout.take() {
        let mut out = BufReader::new(out);
        let _ = out.read_line(&mut said);
        if said.trim_end() == READY {
            return Reply::text(Exit::Success, "");
        }
        let _ = out.read_to_string(&mut said);
    }
    let exit = daemon
        .wait()
        .ok()
        .and_then(|status| u8::try_from(status.code()?).ok())
        .and_then(|code| Exit::try_from(code).ok())
        .filter(|exit| *exit != Exit::Success)
        .unwrap_or(Exit::Usage);
    if said.trim().is_empty() {
        said = format!(
            "failed   the cloud daemon ended while it started; {} says why",
            log.display()
        );
    }
    Reply::text(exit, said)
}

/// `ignite internal cloud-daemon --serve`: runs the daemon of the saved session until it has
/// answered every request.
pub fn serve(cwd: &Path) -> Reply {
    let session = match crate::cloud::session() {
        Ok(Some(session)) => session,
        Ok(None) => return Reply::text(Exit::Usage, "failed   no cloud session is saved here"),
        Err(reply) => return reply,
    };
    let socket = ignite_daemon::server::default_socket();
    let socket = socket.to_string_lossy();
    let listener = match ignite_os::Native.listen(&socket) {
        Ok(listener) => listener,
        // Another command's daemon started first, and serves this one's command too.
        Err(error) if error.kind() == std::io::ErrorKind::AddrInUse => {
            return Reply::text(Exit::Success, READY);
        }
        Err(error) => return cannot_serve(&socket, &error),
    };
    let daemon = match crate::cloud::start_daemon(&session, cwd) {
        Ok(daemon) => daemon,
        Err(error) => return crate::cloud::failed(&error),
    };
    eprintln!("ignite: cloud daemon {} listens", std::process::id());
    let served = ignite_daemon::server::serve_cloud(daemon.server, &socket, listener, || {
        crate::cloud::print_now(READY);
    });
    match served {
        Ok(()) => Reply::text(Exit::Success, ""),
        Err(error) => cannot_serve(&socket, &error),
    }
}

pub fn cannot_serve(socket: &str, error: &std::io::Error) -> Reply {
    Reply::text(
        Exit::Usage,
        format!("failed   cannot serve {socket}: {error}"),
    )
}

pub fn home() -> PathBuf {
    ignite_daemon::update::Home::from_env().root
}

/// Copies what the daemon notes in `log` from now on to `out`, until this is dropped.
pub struct Notes {
    copying: Option<(Sender<()>, JoinHandle<()>)>,
}

impl Notes {
    /// The daemon's notes on this command's standard error.
    pub fn show() -> Notes {
        Notes::copy(home().join(LOG), std::io::stderr())
    }

    fn copy(log: PathBuf, mut out: impl std::io::Write + Send + 'static) -> Notes {
        let mut from = std::fs::metadata(&log).map_or(0, |file| file.len());
        let (ended, end) = mpsc::channel::<()>();
        let copying = std::thread::Builder::new()
            .name("ignite-cloud-notes".to_owned())
            .spawn(move || {
                loop {
                    let last =
                        !matches!(end.recv_timeout(NOTES_POLL), Err(RecvTimeoutError::Timeout));
                    let added = read_from(&log, from).unwrap_or_default();
                    from += added.len() as u64;
                    let _ = out.write_all(&added);
                    if last {
                        return;
                    }
                }
            })
            .ok()
            .map(|thread| (ended, thread));
        Notes { copying }
    }
}

impl Drop for Notes {
    fn drop(&mut self) {
        if let Some((ended, thread)) = self.copying.take() {
            drop(ended);
            let _ = thread.join();
        }
    }
}

fn read_from(log: &Path, from: u64) -> std::io::Result<Vec<u8>> {
    let mut file = File::open(log)?;
    file.seek(SeekFrom::Start(from))?;
    let mut added = Vec::new();
    file.read_to_end(&mut added)?;
    Ok(added)
}

#[cfg(test)]
mod tests {
    use std::io::Write;
    use std::sync::{Arc, Mutex};

    use super::*;

    #[derive(Clone, Default)]
    struct Shown(Arc<Mutex<Vec<u8>>>);

    impl Write for Shown {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn a_command_shows_the_notes_added_while_it_runs_and_no_earlier_ones() {
        let folder = ignite_core::test_files::temp_dir().join("cloud-notes");
        std::fs::create_dir_all(&folder).unwrap();
        let log = folder.join(LOG);
        std::fs::write(&log, "an earlier command\n").unwrap();
        let shown = Shown::default();
        let notes = Notes::copy(log.clone(), shown.clone());
        let mut daemon = OpenOptions::new().append(true).open(&log).unwrap();
        writeln!(daemon, "this command").unwrap();
        drop(notes);
        assert_eq!(*shown.0.lock().unwrap(), b"this command\n");
        let _ = std::fs::remove_dir_all(&folder);
    }
}
