//! Telling a cloud session which of its commands died, and what they had finished.
//!
//! Claude's cloud restarts a container while commands run in it. The disk survives and every
//! process dies, the session's daemon with them. The worker learned only that a background
//! command had stopped, and repeated the whole command without knowing what it still had to do.
//!
//! The next daemon of the container finds the handle of each such command still `running`
//! (see `server/resume.rs`) and notes it here ([`note`]), in a file in the Ignite home. The next
//! `ignite` command that prints for the worker takes the notes and prints a line for each
//! ([`take`]). They wait in a file because the first command after a restart may be the
//! repository's `Stop` hook, whose output the worker never sees.

use std::fmt::Write as _;
use std::fs;
use std::io::Write as _;
use std::path::Path;

use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use ignite_core::ids::Handle;
use ignite_core::time::Timestamp;
use ignite_store::local::{handles, results};

/// The file in the Ignite home that holds one note on each line.
const FILE: &str = "interrupted.jsonl";

/// A command that died before it wrote its reply.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Note {
    handle: Handle,
    verb: String,
    args: Vec<String>,
    started_at: Timestamp,
}

/// Whether `verb` runs checks, whose results a repeat of the command reuses.
fn runs_checks(verb: &str) -> bool {
    matches!(verb, "check" | "land" | "test")
}

/// Notes that the command of `handle` died, if it is one that runs checks. `conn` is the
/// daemon's local database, which says when the command started.
pub fn note(home: &Path, conn: &Connection, handle: &Handle, verb: &str, args: &[String]) {
    if !runs_checks(verb) {
        return;
    }
    let started = handles::get(conn, handle.as_str())
        .ok()
        .flatten()
        .and_then(|row| Timestamp::parse(&row.started_at).ok());
    let Some(started_at) = started else {
        return;
    };
    let note = Note {
        handle: handle.clone(),
        verb: verb.to_owned(),
        args: args.to_vec(),
        started_at,
    };
    let written = serde_json::to_string(&note)
        .map_err(std::io::Error::other)
        .and_then(|line| {
            let mut file = fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(home.join(FILE))?;
            writeln!(file, "{line}")
        });
    if let Err(error) = written {
        eprintln!("ignite: {handle} was cut off, which could not be noted: {error}");
    }
}

/// Takes the notes in `home`, as one line each that names the command and how many checks have
/// passed since it started, in results already stored and in the output of commands that died.
pub fn take(home: &Path) -> Vec<String> {
    let file = home.join(FILE);
    let Ok(text) = fs::read_to_string(&file) else {
        return Vec::new();
    };
    let _ = fs::remove_file(&file);
    let conn = ignite_store::local::open(&home.join("daemon.db")).ok();
    text.lines()
        .filter_map(|line| serde_json::from_str::<Note>(line).ok())
        .map(|note| {
            let stored = conn
                .as_ref()
                .and_then(|conn| results::passed_since(conn, &note.started_at.to_string()).ok())
                .unwrap_or(0);
            let unstored =
                crate::checks::cut_off::passed_since(&home.join("outputs"), note.started_at);
            line(&note, stored + unstored)
        })
        .collect()
}

fn line(note: &Note, passed: usize) -> String {
    /// The most characters of the command's arguments the line repeats.
    const ARGS: usize = 120;
    let mut command = format!("ignite {}", note.verb);
    for arg in &note.args {
        let _ = write!(command, " {}", arg.replace(char::is_whitespace, " "));
    }
    if command.chars().count() > ARGS {
        command = command.chars().take(ARGS).collect::<String>() + "…";
    }
    format!(
        "cut off  `{command}` ({}) died before it finished, as when the container restarts; \
         {passed} checks that passed since it began are recorded, and repeating it reuses them",
        note.handle
    )
}
