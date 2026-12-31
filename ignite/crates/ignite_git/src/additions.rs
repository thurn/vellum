//! Merging a conflict in which both sides only added lines at one place, by keeping both.
//!
//! Two tickets that each add an arm to one long `match` or an entry to one list conflict,
//! although neither touched a line of the other. Resolving those by hand took workers about 17
//! agent-hours on 2026-12-30. [`merge`] writes `ours`' lines and then `theirs`'. Git cannot say
//! whether the result compiles, so whoever uses it has to check.
//!
//! Each conflicting file is merged again in git's `diff3` style, which shows the base lines of
//! each hunk. A hunk qualifies only when it has none: then neither side removed or changed a line
//! there.

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, Ordering};

use ignite_core::ids::Commit;
use ignite_core::traits::{Error, Result};

use crate::cmd;
use crate::objects::{self, Merged};

/// [`objects::merge`], resolving the conflicts described above when every conflicting file is
/// one `resolves` accepts and every hunk of each qualifies. Otherwise the conflict stands.
pub(crate) fn merge(
    repo: &Path,
    base: &Commit,
    ours: &Commit,
    theirs: &Commit,
    resolves: &dyn Fn(&str) -> bool,
) -> Result<Merged> {
    let (tree, conflicts) = objects::merge_all(repo, base, ours, theirs)?;
    let Some(files) = conflicts else {
        return Ok(Merged::Clean(tree));
    };
    let merged = Merged::Conflict(files.clone());
    if !files.iter().all(|file| resolves(file)) {
        return Ok(merged);
    }
    let mut blobs = Vec::new();
    for file in &files {
        // A side that added, removed or renamed the file, or changed its mode, did more than
        // add lines to it.
        let modes = [base, ours, theirs].map(|commit| mode(repo, commit.as_str(), file));
        let [Some(a), Some(b), Some(c)] = modes.map(Result::transpose) else {
            return Ok(merged);
        };
        let (a, b, c) = (a?, b?, c?);
        if a != b || b != c || !a.starts_with("100") {
            return Ok(merged);
        }
        let Some(text) = diff3(repo, [base, ours, theirs], file)?
            .and_then(|text| keep_both(&text, ours.as_str(), theirs.as_str()))
        else {
            return Ok(merged);
        };
        blobs.push((a, write_blob(repo, &text)?, file.clone()));
    }
    Ok(Merged::Clean(replace(repo, &tree, &blobs)?))
}

/// `file` of `base`, `ours` and `theirs` merged as text, with `diff3` markers that end in the
/// names `keep_both` looks for, or `None` for what Git cannot merge as text.
///
/// The tree of `git merge-tree` will not do: it holds what the merge driver that
/// `.gitattributes` names for the file wrote, and a driver that cannot merge leaves markers of
/// its own, without the base lines. `git merge-file` runs no driver.
fn diff3(repo: &Path, commits: [&Commit; 3], file: &str) -> Result<Option<Vec<u8>>> {
    let [base, ours, theirs] = commits;
    let mut paths = Vec::new();
    let mut versions = || {
        for commit in [ours, base, theirs] {
            let path = scratch(repo)?;
            fs::write(&path, blob(repo, &format!("{commit}:{file}"))?)
                .map_err(|error| Error::Io(format!("{}: {error}", path.display())))?;
            paths.push(path);
        }
        let mut command = cmd::git(repo, ["merge-file", "-p", "--diff3"]);
        command.args(["-L", ours.as_str(), "-L", "base", "-L", theirs.as_str()]);
        command.args(&paths);
        let out = cmd::output(&mut command)?;
        // The exit status counts the conflicts, up to 127, and is higher for an error, as for
        // a binary file.
        let merged = out.status.code().is_some_and(|code| code < 128);
        Ok(merged.then_some(out.stdout))
    };
    let merged = versions();
    for path in &paths {
        let _ = fs::remove_file(path);
    }
    merged
}

/// A new path for a temporary file in the repository's git directory.
fn scratch(repo: &Path) -> Result<PathBuf> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = cmd::run(repo, ["rev-parse", "--absolute-git-dir"])?;
    let name = format!(
        "ignite-merge-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    );
    Ok(Path::new(dir.trim()).join(name))
}

/// The text of `conflicted` with each hunk replaced by `ours`' lines and then `theirs`', or
/// `None` when a hunk has base lines or there is no hunk to resolve, as in a binary file. The
/// markers end in the names the merge was given, so a marker the file holds as text is not one.
fn keep_both(conflicted: &[u8], ours: &str, theirs: &str) -> Option<Vec<u8>> {
    #[derive(PartialEq)]
    enum In {
        Text,
        Ours,
        Base,
        Theirs,
    }
    let marker = |line: &[u8], start: &str, name: &str| {
        line.strip_suffix(b"\n")
            .and_then(|line| line.strip_prefix(start.as_bytes()))
            .is_some_and(|rest| rest == name.as_bytes())
    };
    let (mut at, mut hunks) = (In::Text, 0);
    let mut kept = Vec::with_capacity(conflicted.len());
    for line in conflicted.split_inclusive(|byte| *byte == b'\n') {
        match at {
            In::Text if marker(line, "<<<<<<< ", ours) => at = In::Ours,
            In::Ours if line.starts_with(b"||||||| ") => at = In::Base,
            In::Base if line == b"=======\n" => at = In::Theirs,
            In::Base => return None,
            In::Theirs if marker(line, ">>>>>>> ", theirs) => {
                at = In::Text;
                hunks += 1;
            }
            In::Text | In::Ours | In::Theirs => kept.extend_from_slice(line),
        }
    }
    (at == In::Text && hunks > 0).then_some(kept)
}

/// The mode of `file` in `commit`, or `None` when the commit does not hold it.
fn mode(repo: &Path, commit: &str, file: &str) -> Result<Option<String>> {
    let entry = cmd::run(repo, ["--literal-pathspecs", "ls-tree", commit, "--", file])?;
    Ok(entry.split_whitespace().next().map(str::to_owned))
}

fn blob(repo: &Path, object: &str) -> Result<Vec<u8>> {
    let mut command = cmd::git(repo, ["cat-file", "blob", object]);
    let out = cmd::output(&mut command)?;
    if !out.status.success() {
        return Err(Error::Io(cmd::failure(&command, &out)));
    }
    Ok(out.stdout)
}

fn write_blob(repo: &Path, text: &[u8]) -> Result<String> {
    let mut command = cmd::git(repo, ["hash-object", "-w", "--stdin"]);
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let failed = |error| Error::Io(format!("git hash-object: {error}"));
    let mut child = command.spawn().map_err(failed)?;
    if let Some(mut stdin) = child.stdin.take() {
        std::io::Write::write_all(&mut stdin, text).map_err(failed)?;
    }
    let out = child.wait_with_output().map_err(failed)?;
    if !out.status.success() {
        return Err(Error::Io(cmd::failure(&command, &out)));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

/// `tree` with each (mode, blob, path) in place, built in an index of its own.
fn replace(repo: &Path, tree: &str, blobs: &[(String, String, String)]) -> Result<String> {
    let index = scratch(repo)?;
    let run = |args: &[&OsStr]| {
        let mut command = cmd::git(repo, args);
        command.env("GIT_INDEX_FILE", &index);
        let out = cmd::output(&mut command)?;
        if !out.status.success() {
            return Err(Error::Io(cmd::failure(&command, &out)));
        }
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
    };
    let written = (|| {
        run(&["read-tree".as_ref(), tree.as_ref()])?;
        for (mode, blob, path) in blobs {
            let entry = format!("{mode},{blob},{path}");
            run(&[
                "update-index".as_ref(),
                "--cacheinfo".as_ref(),
                entry.as_ref(),
            ])?;
        }
        run(&["write-tree".as_ref()])
    })();
    let _ = fs::remove_file(&index);
    written
}
