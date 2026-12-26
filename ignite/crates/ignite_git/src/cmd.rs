//! Running the `git` executable with an environment that cannot be steered by the caller's.
//!
//! Every call clears the variables that would point git at another repository or index, so a
//! daemon started from inside a git hook still works on the tree it names. Output is in the C
//! locale and git never prompts for credentials, so a remote that wants a password fails at once
//! instead of hanging.

use std::ffi::OsStr;
use std::path::Path;
use std::process::{Command, Output};

use ignite_core::ids::{Commit, IdError, Oid};
use ignite_core::traits::{Error, Result};

/// Variables that would make git act on something other than the tree it runs in.
const CLEARED: &[&str] = &[
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_COMMON_DIR",
    "GIT_PREFIX",
];

/// The setting that decides what Git does with a file added to a folder the other side renamed.
pub(crate) const DIRECTORY_RENAMES: &str = "merge.directoryRenames";

/// A `git` command in `dir`, not yet run.
/// Automatic maintenance can hold a fetch open while Git repacks the shared object store.
/// Disable it for Ignite's commands. The daemon runs maintenance itself in a loop of its own
/// ([`crate::upkeep`]), so a repack never holds up its other work.
///
/// `merge.directoryRenames` makes a rebase or a replay move a file that one side added to a folder
/// that the other side renamed. With Git's default each such file is a conflict: on December 24,
/// 2026 the landing of a change that moved a folder ended because another ticket had added one
/// file to the old folder.
pub(crate) fn git<I, S>(dir: &Path, args: I) -> Command
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let mut command = Command::new("git");
    command
        .current_dir(dir)
        .args(["-c", "maintenance.auto=false"])
        .args(["-c", &format!("{DIRECTORY_RENAMES}=true")])
        .args(args);
    for name in CLEARED {
        command.env_remove(name);
    }
    command
        .env("LC_ALL", "C")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_EDITOR", "true");
    command
}

/// Runs a command and returns its output whatever its exit status.
pub(crate) fn output(command: &mut Command) -> Result<Output> {
    let started = std::time::Instant::now();
    let out = command
        .output()
        .map_err(|error| Error::Io(format!("cannot run git: {error}")));
    // The first argument after the `-c` options is the subcommand; `git(...)` puts them first.
    let subcommand = command
        .get_args()
        .map(OsStr::to_string_lossy)
        .find(|arg| !arg.starts_with('-') && !arg.contains('='))
        .map_or_else(String::new, std::borrow::Cow::into_owned);
    ignite_core::own_work::record(
        &format!("git {subcommand}"),
        started.elapsed().as_secs_f64(),
    );
    out
}

/// Runs `git <args>` in `dir` and returns its standard output, failing on a non-zero exit.
/// Public for the simulator's extractor, which reads the history and configuration files of a
/// checkout.
pub fn run<I, S>(dir: &Path, args: I) -> Result<String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    checked(&mut git(dir, args))
}

/// Runs a prepared command and returns its standard output, failing on a non-zero exit.
pub(crate) fn checked(command: &mut Command) -> Result<String> {
    let out = output(command)?;
    if out.status.success() {
        return Ok(String::from_utf8_lossy(&out.stdout).into_owned());
    }
    Err(Error::Io(failure(command, &out)))
}

/// A one-line description of a failed command, naming its arguments and git's message.
pub(crate) fn failure(command: &Command, out: &Output) -> String {
    let args: Vec<_> = command.get_args().map(OsStr::to_string_lossy).collect();
    let stderr = String::from_utf8_lossy(&out.stderr);
    format!(
        "git {} failed ({}): {}",
        without_credentials(&args.join(" ")),
        out.status,
        without_credentials(stderr.trim())
    )
}

/// `text` with the user and password removed from every URL in it, so none reaches a log.
fn without_credentials(text: &str) -> String {
    let mut parts = text.split("://");
    let mut clean = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let end = part
            .find(|c: char| c == '/' || c == '\'' || c.is_whitespace())
            .unwrap_or(part.len());
        let start = part[..end].rfind('@').map_or(0, |at| at + 1);
        clean.push_str("://");
        clean.push_str(&part[start..]);
    }
    clean
}

pub(crate) fn commit(text: &str) -> Result<Commit> {
    Commit::new(text.trim()).map_err(|e| invalid(&e))
}

pub(crate) fn oid(text: &str) -> Result<Oid> {
    Oid::new(text.trim()).map_err(|e| invalid(&e))
}

fn invalid(error: &IdError) -> Error {
    Error::Invalid(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_url_loses_its_credentials() {
        assert_eq!(
            without_credentials("unable to access 'https://me:secret@host.test/a@b/': 403"),
            "unable to access 'https://host.test/a@b/': 403"
        );
    }

    #[test]
    fn a_failure_names_the_arguments_and_the_message() {
        let dir = ignite_core::test_files::temp_dir();
        let error = run(&dir, ["rev-parse", "--verify", "no-such-ref-anywhere"]).unwrap_err();
        let Error::Io(message) = error else {
            panic!("expected an I/O error, got {error:?}");
        };
        assert!(message.contains("rev-parse --verify no-such-ref-anywhere failed"));
    }
}
