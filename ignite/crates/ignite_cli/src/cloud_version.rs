//! Running the release branch's `ignite` when this one is older (see
//! `ignite_daemon::cloud_version`), before a cloud session's `ignite start` and before each of its
//! landings. `ignite start` saves the session before updating, so a worker can give the ticket
//! back if the update's fetch is refused. A landing refreshes again because the session may have
//! started hours earlier. A shallow clone fetches its history before fetching the release ref.

use std::path::Path;
use std::sync::Arc;

use ignite_core::protocol::client::{Exit, Reply};
use ignite_core::protocol::cloud::CloudSessionFile;
use ignite_core::refname::tracking_ref;
use ignite_core::traits::Error;
use ignite_daemon::cloud_hub::CloudHub;
use ignite_daemon::cloud_progress::{CheckoutStep, ProgressSink};
use ignite_daemon::cloud_save::{refused_fetch_reply, report_saved_head, save_head};
use ignite_daemon::cloud_version::{self, Need, Version};
use ignite_daemon::update::{ExecutableStore, Home};

/// Set for the newer executable to the commit it was built from, so that it runs the command
/// without comparing again, even when the release branch moved during the build. It names a commit
/// rather than being a plain flag because every process the command starts inherits it.
const UPDATED_TO: &str = "IGNITE_CLOUD_UPDATED_TO";

/// When this executable is behind the release branch, builds the newer one, links it in place
/// of this one and runs this command again with it, answering with its exit code; it printed
/// its own output. Its notes go to standard error, so `--json` output stays one object.
/// A start can keep its executable if the update fails. A landing stops when it knows its
/// executable is behind and the update fails.
/// A start takes the newest published build rather than compile one ([`Need::Recent`]).
/// The release must be fetched and compared before the command can proceed. A transport error
/// gets one retry, and an access refusal stops immediately.
pub fn run_newest(
    cwd: &Path,
    verb: &str,
    progress: Option<&Arc<dyn ProgressSink>>,
    landing_session: Option<&CloudSessionFile>,
) -> Option<Reply> {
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
    let stopped = |mut reply: Reply| {
        // A start has only traded its code. A landing already has a checkout whose work
        // must be recoverable even though the daemon never saw this command.
        if let Some(session) = landing_session {
            let hub = CloudHub::new(session.clone());
            let branch = format!("{}{}", config.repository.saved_prefix(), hub.ticket_id());
            let base = tracking_ref(remote, &config.repository.staging);
            let scratch = Home::from_env().root.join("bundles");
            report_saved_head(&mut reply, save_head(&hub, &repo, &branch, &base, &scratch));
        }
        Some(reply)
    };
    let fetch = progress.map(|sink| CheckoutStep::begin(sink, "checkout-fetch"));
    match cloud_version::unshallow(&repo, remote) {
        Ok(true) => eprintln!("step     fetched the whole history: the clone was shallow"),
        Ok(false) => {}
        Err(error) => {
            let stage = format!("fetching checkout history before ignite {verb}");
            return stopped(refresh_failure(&error, &stage, verb));
        }
    }
    let tip = match cloud_version::fetch_release(&repo, remote, release) {
        Ok(tip) => tip,
        Err(error) => {
            let stage = format!("fetching {release} before ignite {verb}");
            return stopped(refresh_failure(&error, &stage, verb));
        }
    };
    let master = match cloud_version::compare(&repo, &tip, version.as_ref()) {
        Ok(Version::Behind { master, .. }) => master,
        Ok(Version::Current | Version::Unknown) => return None,
        Err(_) => {
            return stopped(Reply::text(
                Exit::Usage,
                format!("failed   could not compare ignite with {release} before ignite {verb}"),
            ));
        }
    };
    drop(fetch);
    let work = Home::from_env().update_dir();
    let need = match &version {
        Some(version) if verb == "start" => Need::Recent(version),
        _ => Need::Release,
    };
    let newer = match cloud_version::rebuild(&repo, &own, &master, need, &work, progress) {
        Ok(Some(newer)) => newer,
        Ok(None) => return None,
        Err(error) if landing_session.is_some() => {
            return Some(Reply::text(
                Exit::Usage,
                format!("failed   cannot prepare ignite at {master} for land: {error}"),
            ));
        }
        Err(error) => {
            eprintln!("note     ignite at {master} did not build, so this one runs: {error}");
            return None;
        }
    };
    let path = std::env::var_os("PATH").unwrap_or_default();
    if let Err(error) = cloud_version::relink(&path, &own, &newer) {
        eprintln!("note     the ignite on PATH still runs the older build: {error}");
    }
    // A start may get an older build than the release's, which names its own commit.
    let updated = ExecutableStore::version_of(&newer).unwrap_or(master);
    let status = std::process::Command::new(&newer)
        .args(std::env::args_os().skip(1))
        .env(UPDATED_TO, updated.as_str())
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

/// Git can print private remote information. Report the operation and failure category alone.
fn refresh_failure(error: &Error, stage: &str, verb: &str) -> Reply {
    if error.access_refused() {
        return refused_fetch_reply(error, stage);
    }
    if error.transient_transport() {
        return Reply::text(
            Exit::Unreachable,
            format!(
                "offline  a Git transport error persisted after retrying while {stage}\n\
                 next     run ignite {verb} again when the remote is reachable"
            ),
        );
    }
    Reply::text(
        Exit::Unreachable,
        format!("offline  Git could not complete the operation while {stage}"),
    )
}
