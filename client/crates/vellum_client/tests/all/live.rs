//! The live socket: an app paused on the first frame of `pay-default` answers `tree` with
//! the table, `do` with the result of the action, and `png` with the path of a picture.

#![cfg(any(unix, windows))]

use std::io::{self, BufRead, BufReader, Read, Write};
#[cfg(unix)]
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

#[cfg(windows)]
use socket2::{Domain, SockAddr, Socket, Type};
use vellum_client::app::{FIRST_SHOWN, LIVE_SOCKET};

const CARD: &str = "card \"Staff of the Storyteller\"";

/// The app, stopped when dropped.
pub(super) struct App(pub(super) Child);

impl Drop for App {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Sends `request` to the socket at `path` and reads the answer through the end of the
/// connection.
pub(super) fn exchange(path: &str, request: &str) -> String {
    try_exchange(Path::new(path), request).expect("the socket answers")
}

pub(super) fn try_exchange(path: &Path, request: &str) -> io::Result<String> {
    #[cfg(unix)]
    return exchange_stream(UnixStream::connect(path)?, request);

    #[cfg(windows)]
    {
        if path.starts_with(r"\\.\pipe\") {
            let pipe = std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(path)?;
            return exchange_stream(pipe, request);
        }
        let socket = Socket::new(Domain::UNIX, Type::STREAM, None)?;
        socket.connect(&SockAddr::unix(path)?)?;
        exchange_stream(socket, request)
    }
}

fn exchange_stream(mut stream: impl Read + Write, request: &str) -> io::Result<String> {
    writeln!(stream, "{request}")?;
    let mut answer = String::new();
    stream.read_to_string(&mut answer)?;
    Ok(answer)
}

/// Returns the first line of the answer and the rest.
fn ask(path: &str, request: &str) -> (String, String) {
    let answer = exchange(path, request);
    let (status, body) = answer.split_once('\n').unwrap_or((&answer, ""));
    (status.to_owned(), body.to_owned())
}

#[test]
fn a_running_app_answers_tree_do_and_png() {
    // Short, because a socket's path may not be much over 100 bytes, and a temporary folder
    // on macOS is already half that.
    let temp = if cfg!(windows) {
        std::env::temp_dir()
    } else {
        PathBuf::from("/tmp")
    };
    let folder = temp.join(format!("client-live-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("a folder for the socket and pictures");
    let mut child = Command::new(env!("CARGO_BIN_EXE_vellum_test"))
        .args(["--fixture", "pay-default", "--pause-at", "0ms"])
        .args(["--window", "none"])
        .env("TMPDIR", &folder)
        .stdout(Stdio::piped())
        .spawn()
        .expect("the app starts");
    let stdout = child.stdout.take().expect("the app's output is a pipe");
    let app = App(child);
    // Kept open to the end: the app dies when it prints to a closed pipe.
    let mut lines = BufReader::new(stdout).lines();
    let path = lines
        .by_ref()
        .map_while(Result::ok)
        .find_map(|line| {
            line.strip_prefix(&format!("{LIVE_SOCKET} "))
                .map(str::to_owned)
        })
        .expect("the app names its socket");
    #[cfg(unix)]
    assert_eq!(Path::new(&path).parent(), Some(folder.as_path()));
    #[cfg(windows)]
    assert!(path.starts_with(r"\\.\pipe\"), "{path}");

    // The socket opens before the renderer is ready. The first frame shows the fixture's
    // initial board, even if the host misses ticks while starting up.
    assert!(
        lines
            .by_ref()
            .map_while(Result::ok)
            .any(|line| line.starts_with(FIRST_SHOWN)),
        "the app exited before showing its first frame"
    );
    let (status, tree) = ask(&path, "tree");
    assert_eq!(status, "ok", "{tree}");
    assert!(tree.contains(CARD), "{tree}");
    let clock = tree.lines().next().unwrap_or_default();
    assert!(clock.starts_with("t=") && clock.ends_with("ms"), "{tree}");

    let (status, picture) = ask(&path, "png");
    assert_eq!(status, "ok", "{picture}");
    let size = std::fs::metadata(picture.trim())
        .expect("the picture was written")
        .len();
    assert!(size > 1000, "{picture} holds {size} bytes");
    let _ = std::fs::remove_file(picture.trim());

    let (status, body) = ask(&path, &format!("do hover {CARD}"));
    assert_eq!(status, "ok", "{body}");

    let (status, why) = ask(&path, "do press button \"No Such Button\"");
    assert_eq!(status, "error");
    assert!(why.contains("No Such Button"), "{why}");

    let (status, why) = ask(&path, "jump");
    assert_eq!(status, "error");
    assert!(why.contains("tree, png, do <action> or quit"), "{why}");

    check_console(&path, app.0.id());

    // Quit must send the complete reply before ending the run and removing the socket.
    assert_eq!(exchange(&path, "quit"), "ok\n");
    let mut app = app;
    let ended = app.0.wait().expect("the app ends after quit");
    assert!(ended.success(), "{ended}");
    assert!(
        !std::path::Path::new(&path).exists(),
        "the socket is removed"
    );
    drop(app);
    let _ = std::fs::remove_dir_all(&folder);
}

/// The windowless app serves console requests alongside the older frame requests.
fn check_console(path: &str, pid: u32) {
    assert_eq!(
        Path::new(path).file_name().and_then(|n| n.to_str()),
        Some(format!("vellum-console-{pid}.sock").as_str())
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(path)
            .expect("socket metadata")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600, "socket mode must be 0600, got {mode:o}");
    }

    let (status, body) = ask(path, "run status");
    assert_eq!(status, "ok", "{body}");
    assert!(body.contains("screen:"), "{body}");
    assert!(body.contains("version:"), "{body}");

    let (status, json) = ask(path, r#"complete "rew" 3"#);
    assert_eq!(status, "ok", "{json}");
    let completions: vellum_console::Completions =
        serde_json::from_str(&json).expect("valid completions JSON");
    assert_eq!(completions.replace, 0..3);
    assert!(
        completions.items.iter().any(|item| item.text == "rewind"),
        "expected 'rewind' completion, got {completions:?}"
    );

    let (status, json_unquoted) = ask(path, "complete rew 3");
    assert_eq!(status, "ok", "{json_unquoted}");
    let unquoted: vellum_console::Completions =
        serde_json::from_str(&json_unquoted).expect("valid unquoted completions JSON");
    assert!(unquoted.items.iter().any(|item| item.text == "rewind"));

    let edit = |key: &str| -> serde_json::Value {
        let (status, json) = ask(path, &format!("edit 1 \"{key}\""));
        assert_eq!(status, "ok", "{json}");
        serde_json::from_str(&json).expect("editor display")
    };
    assert_eq!(edit("Paste rew")["ghost"], "ind");
    assert_eq!(edit("Tab")["buffer"], "rewind");
    edit("CtrlC");
    edit("Paste status");
    assert_eq!(edit("Enter")["submit"], "status");
    edit("CtrlR");
    assert_eq!(edit("s")["match"], "status");
}

/// Open the installed client without a network endpoint, retaining its local session for
/// checking which game the live feed is actually displaying.
pub(super) fn installed_local(
    folder: &Path,
    handoff: &[u8],
) -> (
    crate::ffi::app::TestApp,
    std::sync::Arc<vellum_session::Sessions>,
) {
    use std::sync::{Arc, mpsc};

    let (capture, session) = mpsc::channel();
    let app = crate::ffi::app::TestApp::start_with_handoff(
        Arc::new(move |live, _| {
            assert!(capture.send(live.sessions()).is_ok());
            live
        }),
        folder,
        handoff,
    );
    let sessions = session
        .recv_timeout(crate::ffi::app::WAIT)
        .expect("the installed app built its session");
    (app, sessions)
}

/// The opponent has already locked its split when the local editor opens.
pub(super) fn concede_to_sideboard(app: &mut crate::ffi::app::TestApp) {
    app.wait_for("the menu button", |app| app.can_press("Menu"));
    app.click("Menu");
    app.wait_for("Concede", |app| app.can_press("Concede"));
    app.click("Concede");
    app.wait_for("Confirm Concede", |app| app.shows("Confirm Concede"));
    app.click_in("menu footer", "Concede");
    app.wait_for("the private editor", |app| app.shows("sideboard editor"));
}

#[test]
fn best_of_three_local_done_retries_a_refused_save_from_the_installed_client() {
    let _hook = crate::write_failures::hook_lock();
    let dir = tempfile::tempdir().unwrap();
    let handoff = br#"{"start":{"deck":"dimir-hogaak","opponentDeck":"dimir-hogaak","fair":false,"seed":"3"}}"#;
    let (mut app, sessions) = installed_local(dir.path(), handoff);
    app.wait_for("Best of 3", |app| app.can_press("Best of 3"));
    app.click("Best of 3");
    app.click("Start");
    app.wait_for("the first game's analytics choice", |app| {
        app.can_press("No Thanks")
    });
    app.click("No Thanks");
    app.wait_for("game one", crate::ffi::app::TestApp::at_table);
    concede_to_sideboard(&mut app);

    let first = sessions.current().unwrap();
    let first_match = first.view.match_view.as_ref().unwrap();
    let draft = first_match.sideboard.as_ref().unwrap();
    assert_eq!(first_match.remaining_ms, None);
    assert!(first_match.readiness.opponent && !first_match.readiness.you);
    assert!(draft.locked.is_none());
    assert!(app.can_press("Done"));

    let opening = sessions
        .current_replay()
        .unwrap()
        .match_game
        .unwrap()
        .opening;
    let record = dir
        .path()
        .join("replays")
        .join(opening)
        .with_extension("match.record");
    let partial = record.with_extension("partial");
    std::fs::create_dir(&partial).expect("block only the next match checkpoint");
    app.click("Done");
    let record_name = record.file_name().unwrap().to_string_lossy();
    app.wait_for("the refused checkpoint", |app| {
        app.names()
            .iter()
            .any(|name| name.contains(record_name.as_ref()))
    });
    assert!(app.can_press("Done"));
    assert_eq!(sessions.current().unwrap().session, first.session);
    std::fs::remove_dir(&partial).unwrap();

    app.click("Done");
    app.wait_for("the new game on the table", |app| {
        !app.shows("sideboard editor")
            && sessions.current().is_some_and(|next| {
                next.session > first.session
                    && next
                        .view
                        .match_view
                        .is_some_and(|m| m.match_id == first_match.match_id && m.game_number == 2)
            })
    });
    let next = sessions.current_replay().unwrap();
    assert_eq!(next.match_game.unwrap().number, 2);
    app.close(dir.path());
}
