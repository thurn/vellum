//! A raw verification command can replace a Nextest binary after Cargo has
//! released its own lock. Take the same writer lock as managed builds before
//! requesting cores and keep it until every child of the verification exits.

use std::fs::{File, TryLockError};
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use ignite_core::protocol::client::{Exit, Reply, Request};

use crate::build::Use;
use crate::build::holders::{self, OutputsWait};
use crate::steps;

/// Only the children of a run that actually acquired the whole tree inherit this path.
/// A second client of the same session must still wait for the writer normally.
pub(super) const WRITER_TREE: &str = "IGNITE_CARGO_WRITER_TREE";

impl super::RunVerb {
    /// Check in the client, before sending work to a daemon that does not inherit the
    /// calling shell's environment. The shell cannot release its lock until we return.
    pub fn nested_refusal(req: &Request) -> Option<Reply> {
        let tree = std::env::var_os(WRITER_TREE)?;
        let verb = req.verb.as_str();
        match verb {
            "test" | "check" | "land" => {}
            "run" if invokes_cargo(super::run_command(&req.args)?) => {}
            _ => return None,
        }
        let tree = ignite_os::paths::canonicalize(tree).ok()?;
        if !ignite_os::paths::canonicalize(&req.cwd)
            .ok()?
            .starts_with(tree)
        {
            return None;
        }
        // Show a command the caller can paste when no selector needs shell quoting.
        // Other verbs can carry arbitrary scripts or landing notes.
        let direct = if verb == "test"
            && req.args.iter().all(|arg| {
                !arg.is_empty()
                    && arg
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || "-_.:/".contains(c))
            }) {
            format!("`ignite test {}` directly", req.args.join(" "))
        } else {
            format!("`ignite {verb}` directly with the same arguments")
        };
        Some(Reply::text(
            Exit::Conflict,
            format!(
                "refused  nested `ignite {verb}` would wait for the Cargo output lock held by the enclosing `ignite run`\n\
                 next     run {direct} after the enclosing run exits"
            ),
        ))
    }
}

/// The hold of one command on the tree's products.
pub(super) struct Writer {
    // Dropped first, so that no record outlives the lock it describes.
    _record: Option<holders::Holding>,
    _lock: File,
    pub(super) tree: PathBuf,
}

pub(super) fn writer(
    directory: &Path,
    args: &[String],
    tree: Option<&ignite_core::ids::TreeId>,
    files: &dyn Fn(&Path) -> Option<String>,
) -> io::Result<Option<Writer>> {
    let Some(tree) = tree.filter(|_| invokes_cargo(args)) else {
        return Ok(None);
    };
    let activity = steps::current();
    let registered = activity.as_ref().and_then(|a| a.work().tree_path);
    let Some(path) = registered.as_deref().or_else(|| {
        directory
            .ancestors()
            .find(|dir| dir.file_name().is_some_and(|name| name == tree.as_str()))
    }) else {
        return Err(io::Error::other(format!("cannot locate build tree {tree}")));
    };
    let gone = crate::server::caller_probe();
    let lock = crate::build::product_lock(path)?;
    let files = || files(path);
    let plain = format!("published products in use in {tree}");
    let mut waiting = OutputsWait::new(path, None, Use::Replace, plain, &files);
    loop {
        match lock.try_lock() {
            Ok(()) => {
                let program = args.first().map_or("", |word| program(word));
                let record = holders::record(path, program, &[], &Use::Replace, true, || None);
                return Ok(Some(Writer {
                    _record: record,
                    _lock: lock,
                    tree: path.to_owned(),
                }));
            }
            Err(TryLockError::Error(error)) => return Err(error),
            Err(TryLockError::WouldBlock) => {
                if activity.as_ref().is_some_and(|a| a.cancelled())
                    || gone.as_ref().is_some_and(|f| f())
                {
                    return Err(io::Error::other("stopped waiting for Cargo products"));
                }
                waiting.still_waiting("Cargo");
                std::thread::sleep(Duration::from_millis(250));
            }
        }
    }
}

pub(super) fn program(word: &str) -> &str {
    let name = word
        .trim_matches(['"', '\''])
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or_default();
    name.strip_suffix(".exe").unwrap_or(name)
}

// A direct command counts only when Cargo is the program; inside a shell script
// see `shell_invokes_cargo`. A nested "ignite run -- cargo ..." acquires its own
// lock, so it is not a writer in the enclosing command. Shell scripts launched
// by path are opaque.
fn invokes_cargo(args: &[String]) -> bool {
    let mut words = args.iter().map(String::as_str).peekable();
    if words.peek().is_some_and(|s| program(s) == "env") {
        words.next();
        while words
            .peek()
            .is_some_and(|s| s.contains('=') || s.starts_with('-'))
        {
            words.next();
        }
    }
    let Some(command) = words.next() else {
        return false;
    };
    match program(command) {
        "cargo" => writes_products(words),
        "cargo-nextest" => true,
        "sh" | "bash" | "zsh" | "dash" | "cmd" | "pwsh" | "powershell" => {
            while let Some(flag) = words.next() {
                // A cluster of short options such as `-ec` ends with `c`; a long
                // option such as `--norc` does not take the script.
                if flag == "/c"
                    || flag.eq_ignore_ascii_case("-command")
                    || !flag.starts_with("--") && flag.starts_with('-') && flag.ends_with('c')
                {
                    return words.next().is_some_and(shell_invokes_cargo);
                }
                if !flag.starts_with('-') && !flag.starts_with('/') {
                    break;
                }
            }
            false
        }
        _ => false,
    }
}

fn shell_invokes_cargo(script: &str) -> bool {
    let mut quote = None;
    let mut escaped = false;
    script
        .split(|ch| {
            if escaped {
                escaped = false;
            } else if ch == '\\' && quote != Some('\'') {
                escaped = true;
            } else if quote == Some(ch) {
                quote = None;
            } else if quote.is_none() {
                if matches!(ch, '\'' | '"') {
                    quote = Some(ch);
                } else if matches!(ch, '\n' | ';' | '&' | '|' | '{' | '(') {
                    return true;
                }
            }
            false
        })
        .any(|segment| {
            // Any word naming Cargo marks a writer, wherever a wrapper such as
            // `timeout 600`, `if`, `nice` or a quoted assignment puts it. Only a
            // command that prints its arguments, or a nested `ignite run`, which
            // takes its own lock, is left out. Locking too often costs a wait;
            // missing one lets a build replace a test binary while it runs.
            let mut words = segment.split_whitespace();
            let first = words
                .clone()
                .find(|word| !word.contains('=') && !matches!(*word, "!" | "then" | "do"));
            if first.is_some_and(|word| matches!(program(word), "echo" | "printf" | "ignite")) {
                return false;
            }
            while let Some(word) = words.next() {
                match program(word) {
                    "cargo" => {
                        return writes_products(words.clone().map(|w| w.trim_matches(['"', '\''])));
                    }
                    "cargo-nextest" => return true,
                    _ => {}
                }
            }
            false
        })
}

// Subcommands that never build or replace a compiled product share nothing
// with a running test binary. Anything else, including an unknown alias,
// takes the lock.
fn writes_products<'a>(mut args: impl Iterator<Item = &'a str>) -> bool {
    let subcommand = args.find(|arg| !arg.starts_with('+'));
    !subcommand.is_some_and(|sub| {
        matches!(
            sub,
            "fmt" | "metadata" | "tree" | "--version" | "-V" | "locate-project" | "pkgid"
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ignite_core::ids::TreeId;

    #[test]
    fn a_shell_verification_excludes_another_cargo_command_for_the_whole_run() {
        let root =
            ignite_core::test_files::temp_dir().join(format!("cargo-lock-{}", std::process::id()));
        let tree = TreeId::new("tree-03").unwrap();
        let path = root.join(tree.as_str());
        std::fs::create_dir_all(&path).unwrap();
        let args = |command: &[&str]| command.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        let first = args(&[
            "bash",
            "-c",
            "cargo fmt --all && { cargo nextest run --locked && cargo clippy; }",
        ]);
        let second = args(&[
            "bash",
            "-c",
            "cargo fmt --all && { cargo clippy --locked && cargo nextest run; }",
        ]);
        let lock = writer(&path.join("ignite"), &first, Some(&tree), &|_| None)
            .unwrap()
            .unwrap();
        assert!(invokes_cargo(&second));
        let another = crate::build::product_lock(&path).unwrap();
        assert!(matches!(another.try_lock(), Err(TryLockError::WouldBlock)));
        drop(lock);
        assert!(
            writer(&path, &second, Some(&tree), &|_| None)
                .unwrap()
                .is_some()
        );
        for command in [
            args(&["cargo", "test"]),
            args(&["env", "RUSTFLAGS=-Copt-level=1", "/bin/cargo", "build"]),
            args(&["sh", "-ec", "cd ignite; cargo nextest run"]),
            args(&["cmd", "/c", "cargo.exe check"]),
            args(&["bash", "-c", "RUSTFLAGS=\"-C x\" cargo build"]),
            args(&["bash", "-c", "if cargo test; then echo ok; fi"]),
            args(&["bash", "-c", "timeout 600 nice cargo +nightly nextest run"]),
            args(&["bash", "--norc", "-c", "cargo test"]),
        ] {
            assert!(invokes_cargo(&command), "{command:?}");
        }
        for command in [
            args(&["cargo", "fmt", "--all"]),
            args(&["sh", "-c", "cargo metadata --format-version 1"]),
            args(&["echo", "cargo"]),
            args(&["bash", "-c", "echo 'x; cargo' && echo cargo"]),
            args(&["sh", "-c", "ignite run -- cargo test"]),
            args(&["sh", "-c", "python cargo.py"]),
        ] {
            assert!(!invokes_cargo(&command), "{command:?}");
        }
    }
}
