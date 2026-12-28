//! Reuse the Linux executable published for container setup. The mirror follows staging,
//! which can differ from the release by changes outside Ignite. Only a build of exactly
//! the release's inputs can replace a local build.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use ignite_core::config::Config;
use ignite_core::ids::Commit;

use super::{ExecutableStore, git};

/// Called under the update lock. Read the trusted mirror address from the release itself,
/// even if the worker has edited the configuration in its ticket tree.
pub(super) fn install(
    repo: &Path,
    release: &Commit,
    work: &Path,
    store: &ExecutableStore,
) -> Option<PathBuf> {
    if !cfg!(target_os = "linux") {
        return None;
    }
    let config = git(repo, &["show", &format!("{release}:ignite.toml")]).ok()?;
    let mirror = Config::parse("ignite.toml", &config).ok()?.hub.mirror?;
    let url = mirror.url.trim_end_matches('/');
    if !url.starts_with("https://") {
        return None;
    }
    let recent = text(&format!("{url}/ignite-linux-recent-v1.txt"))?;
    let published = matching(repo, release, &recent)?;
    let name = format!("ignite-linux-{published}.tar.zst");
    let index = text(&format!("{url}/{name}.parts"))?;
    let dir = work.join("cloud-binary");
    if dir.exists() {
        fs::remove_dir_all(&dir).ok()?;
    }
    fs::create_dir(&dir).ok()?;
    let installed =
        download(url, &name, &index, &dir).and_then(|path| store.store(release, &path).ok());
    let _ = fs::remove_dir_all(dir);
    installed
}

pub(super) fn matching(repo: &Path, release: &Commit, recent: &str) -> Option<Commit> {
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
    recent
        .lines()
        .take(8)
        .filter(|line| line.len() == 40)
        .filter_map(|line| Commit::new(line).ok())
        .find(|commit| commit == release || inputs(commit).as_ref() == Some(&expected))
}

fn curl(url: &str, limit: &str, seconds: &str) -> Command {
    let mut command = Command::new("curl");
    command.args([
        "-q",
        "-fsS",
        "--max-time",
        seconds,
        "--max-filesize",
        limit,
        "--",
        url,
    ]);
    command
}

fn text(url: &str) -> Option<String> {
    let out = curl(url, "16384", "5").output().ok()?;
    if !out.status.success() {
        return None;
    }
    String::from_utf8(out.stdout).ok()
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
        .stdout(fs::File::create(&archive).ok()?)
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
