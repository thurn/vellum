//! Reuse the Linux executable published for container setup. The mirror follows staging,
//! which can differ from the release by changes outside Ignite. A landing takes only a build of
//! exactly the release's inputs in place of a local build. A start also takes the newest build
//! that the release contains ([`Need::Recent`]).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use ignite_core::config::Config;
use ignite_core::ids::Commit;

use super::{ExecutableStore, IGNITE_SOURCE, Need, git};

/// What the mirror has for a session.
pub(super) enum Published {
    /// The executable is stored at this path.
    Installed(PathBuf),
    /// The running executable is as new as every build the mirror has, so a start keeps it.
    KeepOwn,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Unavailable {
    Missing,
    Stale,
    Unusable,
}

impl Unavailable {
    pub(super) fn reason(self) -> &'static str {
        match self {
            Self::Missing => "the published Ignite binary is missing",
            Self::Stale => "the published Ignite binaries have no matching release inputs",
            Self::Unusable => "the published Ignite binary or its mirror is unusable",
        }
    }
}

/// Called under the update lock. Read the trusted mirror address from the release itself,
/// even if the worker has edited the configuration in its ticket tree.
pub(super) fn install(
    repo: &Path,
    release: &Commit,
    need: Need<'_>,
    work: &Path,
    store: &ExecutableStore,
) -> Result<Published, Unavailable> {
    if !cfg!(target_os = "linux") {
        return Err(Unavailable::Missing);
    }
    let config = git(repo, &["show", &format!("{release}:ignite.toml")])
        .map_err(|_| Unavailable::Missing)?;
    let mirror = Config::parse("ignite.toml", &config)
        .map_err(|_| Unavailable::Unusable)?
        .hub
        .mirror
        .ok_or(Unavailable::Missing)?;
    let url = mirror.url.trim_end_matches('/');
    if !url.starts_with("https://") {
        return Err(Unavailable::Unusable);
    }
    install_from(repo, release, need, work, store, url)
}

pub(super) fn install_from(
    repo: &Path,
    release: &Commit,
    need: Need<'_>,
    work: &Path,
    store: &ExecutableStore,
    url: &str,
) -> Result<Published, Unavailable> {
    let recent = text(&format!("{url}/ignite-linux-recent-v1.txt"));
    let matching = recent
        .as_ref()
        .ok()
        .and_then(|recent| matching(repo, release, recent));
    let (published, stored_as) = match (matching, need) {
        (Some(published), _) => (published, release.clone()),
        (None, Need::Release) => {
            // The part index is published before the recent list is updated. A landing can
            // use the release itself even if the list is missing or still shows older builds.
            return install_commit(url, release, release, work, store).map_err(|error| {
                match (error, recent) {
                    (Unavailable::Missing, Ok(recent)) if listed(&recent).next().is_some() => {
                        Unavailable::Stale
                    }
                    (Unavailable::Missing, Err(Unavailable::Unusable)) => Unavailable::Unusable,
                    _ => error,
                }
            });
        }
        (None, Need::Recent(own)) => {
            let recent = recent?;
            let commit = nearest(repo, release, own, &recent).ok_or(Unavailable::Stale)?;
            if commit == *own {
                return Ok(Published::KeepOwn);
            }
            if store.has(&commit) {
                return Ok(Published::Installed(store.path(&commit)));
            }
            (commit.clone(), commit)
        }
    };
    install_commit(url, &published, &stored_as, work, store)
}

fn install_commit(
    url: &str,
    published: &Commit,
    stored_as: &Commit,
    work: &Path,
    store: &ExecutableStore,
) -> Result<Published, Unavailable> {
    let name = format!("ignite-linux-{published}.tar.zst");
    let index = text(&format!("{url}/{name}.parts"))?;
    let dir = work.join("cloud-binary");
    if dir.exists() {
        fs::remove_dir_all(&dir).map_err(|_| Unavailable::Unusable)?;
    }
    fs::create_dir(&dir).map_err(|_| Unavailable::Unusable)?;
    let installed =
        download(url, &name, &index, &dir).and_then(|path| store.store(stored_as, &path).ok());
    let _ = fs::remove_dir_all(dir);
    installed
        .map(Published::Installed)
        .ok_or(Unavailable::Unusable)
}

/// The newest published commit that `release` contains and that has a change to Ignite's source
/// which `own` lacks, or `own` when it lacks none of theirs. `None` when `release` contains no
/// published commit, so that nothing is known about how old `own` is.
pub(super) fn nearest(repo: &Path, release: &Commit, own: &Commit, recent: &str) -> Option<Commit> {
    let within = |older: &Commit, newer: &Commit| {
        older == newer || ignite_git::refs::is_ancestor(repo, older, newer).unwrap_or(false)
    };
    let newest = listed(recent).find(|commit| within(commit, release))?;
    let source = git(
        repo,
        &[
            "log",
            "-1",
            "--format=%H",
            newest.as_str(),
            "--",
            IGNITE_SOURCE,
        ],
    )
    .ok()?;
    let source = Commit::new(source.trim()).ok()?;
    Some(if within(&source, own) {
        own.clone()
    } else {
        newest
    })
}

/// A retry can see a later release even though none of the build inputs changed.
/// Check the session's own store before contacting the mirror. Apply the same
/// limit and input comparison to stored builds as to published ones.
pub(super) fn stored(repo: &Path, release: &Commit, store: &ExecutableStore) -> Option<Commit> {
    let commits = fs::read_dir(store.root())
        .ok()?
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| name.len() == 40)
        .filter_map(|name| Commit::new(name).ok())
        .filter(|commit| store.has(commit));
    matching_inputs(repo, release, commits.take(8))
}

pub(super) fn matching(repo: &Path, release: &Commit, recent: &str) -> Option<Commit> {
    // The publisher retains 16 entries. The newest may belong to commits the cloud
    // worker has not fetched yet, so check the whole list for identical inputs.
    matching_inputs(repo, release, listed(recent).take(16))
}

fn listed(recent: &str) -> impl Iterator<Item = Commit> + '_ {
    recent
        .lines()
        .filter(|line| line.len() == 40)
        .filter_map(|line| Commit::new(line).ok())
}

fn matching_inputs(
    repo: &Path,
    release: &Commit,
    mut commits: impl Iterator<Item = Commit>,
) -> Option<Commit> {
    let inputs = |commit: &Commit| {
        git(
            repo,
            &[
                "ls-tree",
                commit.as_str(),
                "--",
                "ignite",
                ".cargo",
                "rust-toolchain.toml",
                "rust-toolchain",
            ],
        )
        .ok()
        .filter(|entries| entries.lines().any(|line| line.ends_with("\tignite")))
    };
    let expected = inputs(release)?;
    commits.find(|commit| commit == release || inputs(commit).as_ref() == Some(&expected))
}

fn curl(url: &str, limit: &str, seconds: &str) -> Command {
    let mut command = Command::new("curl");
    command.args([
        "-q",
        "-fsS",
        // A cut or slow transfer costs seconds to repeat, and a local build takes most of an hour.
        "--retry",
        "2",
        "--retry-max-time",
        "120",
        "--max-time",
        seconds,
        "--max-filesize",
        limit,
        url,
    ]);
    command
}

fn text(url: &str) -> Result<String, Unavailable> {
    let out = curl(url, "16384", "5")
        .args(["--write-out", "\n%{http_code}"])
        .output()
        .map_err(|_| Unavailable::Unusable)?;
    if !out.status.success() {
        return Err(if out.stdout.ends_with(b"\n404") {
            Unavailable::Missing
        } else {
            Unavailable::Unusable
        });
    }
    let output = String::from_utf8(out.stdout).map_err(|_| Unavailable::Unusable)?;
    let (body, _) = output.rsplit_once('\n').ok_or(Unavailable::Unusable)?;
    Ok(body.to_owned())
}

/// An executable fits in a single mirror part. A missing, partial, multi-part or
/// incompatible artifact falls back to Cargo without installing anything.
fn download(url: &str, name: &str, index: &str, dir: &Path) -> Option<PathBuf> {
    let part = format!("{name}.part-00");
    let bytes = index
        .trim()
        .strip_prefix(&format!("{part} "))?
        .parse::<u64>()
        .ok()?;
    if !(1..=256 * 1024 * 1024).contains(&bytes) {
        return None;
    }
    let archive = dir.join("release.tar.zst");
    let status = curl(&format!("{url}/{part}"), &bytes.to_string(), "45")
        .arg("--retry-all-errors")
        // A retry must start the file again, which curl cannot do on its standard output.
        .arg("-o")
        .arg(&archive)
        .status()
        .ok()?;
    if !status.success() || fs::metadata(&archive).ok()?.len() != bytes {
        return None;
    }
    let exe = dir.join("ignite");
    let extracted = Command::new("tar")
        .current_dir(dir)
        .args(["-xf", "release.tar.zst", "ignite"])
        .status()
        .ok()?;
    if !extracted.success() || !exe.symlink_metadata().ok()?.is_file() {
        return None;
    }
    Command::new(&exe)
        .arg("--version")
        .stdout(Stdio::null())
        .status()
        .ok()?
        .success()
        .then_some(exe)
}

#[cfg(unix)]
#[test]
fn only_the_complete_runnable_executable_is_accepted() {
    use std::os::unix::fs::PermissionsExt as _;

    let dir =
        ignite_core::test_files::temp_dir().join(format!("cloud-binary-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let download_dir = dir.join("download");
    fs::create_dir_all(&download_dir).unwrap();
    let name = "release.tar.zst";
    let source = dir.join("ignite");
    let part = format!("{name}.part-00");
    let url = format!("file://{}", dir.display());
    for exit in [0, 1] {
        fs::write(&source, format!("#!/bin/sh\nexit {exit}\n")).unwrap();
        fs::set_permissions(&source, fs::Permissions::from_mode(0o755)).unwrap();
        let tar = Command::new("tar")
            .current_dir(&dir)
            .env("COPYFILE_DISABLE", "1")
            .args(["-cf", "-", "ignite"])
            .output()
            .unwrap();
        assert!(tar.status.success());
        let bytes = zstd::encode_all(&tar.stdout[..], 1).unwrap();
        let index = format!("{part} {}\n", bytes.len());
        fs::write(dir.join(&part), &bytes).unwrap();
        let fetch = || download(&url, name, &index, &download_dir);
        assert_eq!(fetch().is_some(), exit == 0);
        fs::write(dir.join(&part), &bytes[..bytes.len() - 1]).unwrap();
        assert_eq!(fetch(), None);
    }
    fs::remove_dir_all(dir).unwrap();
}
