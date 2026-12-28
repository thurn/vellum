//! Running the release branch's `ignite` when this one is older (see
//! `ignite_daemon::cloud_version`), before a cloud session's `ignite start` and before each of its
//! landings. `ignite start` saves the session before updating, so a worker can give the ticket
//! back if the update's fetch is refused. A landing refreshes again because the session may have
//! started hours earlier. A shallow clone fetches its history before fetching the release ref.

use std::path::Path;

use ignite_core::protocol::client::{Exit, Reply};
use ignite_daemon::cloud_save::refused_fetch_reply;
use ignite_daemon::cloud_version::{self, Version};
use ignite_daemon::update::{ExecutableStore, Home};

/// Set for the newer executable to the commit it was built from, so that it runs the command
/// without comparing again, even when the release branch moved during the build. It names a commit
/// rather than being a plain flag because every process the command starts inherits it.
const UPDATED_TO: &str = "IGNITE_CLOUD_UPDATED_TO";

/// When this executable is behind the release branch, builds the newer one, links it in place
/// of this one and runs this command again with it, answering with its exit code; it printed
/// its own output. Its notes go to standard error, so `--json` output stays one object. `None` when
/// this executable is current, is itself that newer one, or its version is unknown, and when
/// the newer one cannot be built, which is noted on standard error and leaves this one to run.
/// A refused fetch stops the command before a build or another fetch.
pub fn run_newest(cwd: &Path, verb: &str) -> Option<Reply> {
    let own = std::env::current_exe().ok()?;
    let version = ExecutableStore::version_of(&own);
    if let (Some(version), Ok(updated)) = (&version, std::env::var(UPDATED_TO))
        && version.as_str() == updated
    {
        return None;
    }
    let (repo, config) = crate::config_above(cwd).ok()?;
    let release = config.repository.release_branch();
    let remote = &config.repository.remote;
    match cloud_version::unshallow(&repo, remote) {
        Ok(true) => eprintln!("step     fetched the whole history: the clone was shallow"),
        Ok(false) => {}
        Err(error) if error.access_refused() => {
            return Some(refused_fetch_reply(
                &error,
                &format!("fetching checkout history before ignite {verb}"),
            ));
        }
        Err(error) => eprintln!(
            "note     the shallow clone was not deepened, so leasing a tree with saved work \
             may fail: {error}"
        ),
    }
    if let Err(error) = cloud_version::fetch_release(&repo, remote, release) {
        if error.access_refused() {
            return Some(refused_fetch_reply(
                &error,
                &format!("fetching {release} before ignite {verb}"),
            ));
        }
        eprintln!(
            "note     {release} was not fetched, so this compares with an older copy: {error}"
        );
    }
    let master = match cloud_version::compare(&repo, remote, release, version.as_ref()) {
        Ok(Version::Behind { newest, master }) => {
            if !cloud_version::is_stored(&own, &master) {
                eprintln!(
                    "step     building ignite at {master}: {newest} changed Ignite after this \
                     executable's commit"
                );
            }
            master
        }
        Ok(Version::Current | Version::Unknown) => return None,
        Err(error) => {
            eprintln!("note     ignite's version was not compared with {release}: {error}");
            return None;
        }
    };
    let work = Home::from_env().update_dir();
    let newer = match cloud_version::rebuild(&repo, &own, &master, &work) {
        Ok(newer) => newer,
        Err(error) => {
            eprintln!("note     ignite at {master} did not build, so this one runs: {error}");
            return None;
        }
    };
    let path = std::env::var_os("PATH").unwrap_or_default();
    if let Err(error) = cloud_version::relink(&path, &own, &newer) {
        eprintln!("note     the ignite on PATH still runs the older build: {error}");
    }
    let status = std::process::Command::new(&newer)
        .args(std::env::args_os().skip(1))
        .env(UPDATED_TO, master.as_str())
        .status();
    let exit = match status {
        Ok(status) => status
            .code()
            .and_then(|code| u8::try_from(code).ok())
            .and_then(|code| Exit::try_from(code).ok())
            .unwrap_or(Exit::Usage),
        Err(error) => {
            return Some(Reply::text(
                Exit::Usage,
                format!("failed   cannot run {}: {error}", newer.display()),
            ));
        }
    };
    Some(Reply::text(exit, ""))
}
