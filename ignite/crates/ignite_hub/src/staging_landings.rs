//! Recording landings that reached `staging` before the hub heard about them.
//!
//! A cloud worker pushes its landing commit directly to the remote's `staging` branch and then
//! calls `POST /cloud/v1/landed`. When the hub is unreachable or the container is reclaimed
//! between those two steps, the commit is on `staging` while the hub still holds the claim open.
//! Before the hub releases a lapsed claim, [`close_if_landed`] checks `staging` for commits
//! carrying that cloud session's `Claude-Session:` trailer and records the landing instead.

use std::collections::BTreeSet;
use std::path::PathBuf;

use rusqlite::Connection;

use ignite_core::ids::{Commit, MachineId, SessionId, TicketId};
use ignite_core::protocol::cloud::session_url;
use ignite_core::protocol::hub::Landed;
use ignite_core::protocol::tickets::LandedWork;
use ignite_core::time::Timestamp;
use ignite_core::traits::Error as GitError;
use ignite_store::{Result, StoreError};

/// How many recent commits on `staging` are searched for a lapsed claim's landing.
const SEARCH_COMMITS: usize = 1_000;

/// The checkout, remote and `staging` branch checked before releasing a lapsed claim.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StagingRepo {
    pub repo: PathBuf,
    pub remote: String,
    pub staging: String,
    pub master: String,
    pub test_paths: Vec<String>,
    /// The release ref daemons build Ignite from and the check family that must pass before a
    /// landing moves it (`repository.release` and `release_family` in `ignite.toml`), or `None`
    /// when the repository names no release. Upkeep compares it with recent landings of Ignite's
    /// source (see `upkeep::release_lag`).
    pub release: Option<ReleaseRef>,
}

/// The release ref and the check family that guards it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseRef {
    pub name: String,
    pub family: String,
}

impl ReleaseRef {
    /// The release `repository` names, when it names both the ref and its family.
    pub fn of(repository: &ignite_core::config::Repository) -> Option<Self> {
        Some(Self {
            name: repository.release.clone()?,
            family: repository.release_family.clone()?,
        })
    }
}

/// Fetches `staging` at most once per upkeep pass or request so multiple lapsed claims share one
/// remote fetch.
pub struct StagingCheck<'a> {
    config: &'a StagingRepo,
    tip: Option<std::result::Result<Option<Commit>, String>>,
}

impl<'a> StagingCheck<'a> {
    pub fn new(config: &'a StagingRepo) -> Self {
        Self { config, tip: None }
    }

    pub(crate) fn tip(&mut self) -> Result<Option<Commit>> {
        if self.tip.is_none() {
            let fetched = match ignite_git::refs::remote_tip(
                &self.config.repo,
                &self.config.remote,
                &self.config.staging,
            ) {
                Ok(commit) => Ok(Some(commit)),
                Err(GitError::NotFound(_)) => Ok(None),
                Err(error) => Err(error.to_string()),
            };
            self.tip = Some(fetched);
        }
        match self.tip.as_ref().expect("tip is populated") {
            Ok(commit) => Ok(commit.clone()),
            Err(message) => Err(StoreError::Invalid(message.clone())),
        }
    }

    /// The checkout, remote and refs this check reads.
    pub(crate) fn config(&self) -> &StagingRepo {
        self.config
    }
}

/// Closes `ticket` as landed if `staging` already holds commits from `session`. Returns `true`
/// when the ticket was closed as landed (or was already no longer held by `session`), so the
/// caller must not release it.
pub fn close_if_landed(
    conn: &mut Connection,
    check: &mut StagingCheck<'_>,
    ticket: &TicketId,
    machine: &MachineId,
    session: &SessionId,
    now: Timestamp,
) -> Result<bool> {
    if !session.as_str().starts_with("cse_") {
        return Ok(false);
    }
    let Some(tip) = check.tip()? else {
        return Ok(false);
    };
    let trailer = format!("Claude-Session: {}", session_url(session.as_str()));
    let matched =
        ignite_git::refs::commits_matching(&check.config.repo, &tip, SEARCH_COMMITS, &trailer)
            .map_err(|e| StoreError::Invalid(e.to_string()))?;
    if matched.is_empty() {
        return Ok(false);
    }
    let mut commits = Vec::with_capacity(matched.len());
    let mut subjects = Vec::with_capacity(matched.len());
    let mut files = BTreeSet::new();
    for (commit, subject) in matched {
        let changed = ignite_git::changed::in_commit(&check.config.repo, &commit)
            .map_err(|e| StoreError::Invalid(e.to_string()))?;
        files.extend(changed);
        commits.push(commit);
        subjects.push(subject);
    }
    let landed = Landed {
        ticket: ticket.clone(),
        machine: machine.clone(),
        session: session.clone(),
        work: LandedWork {
            commits,
            files: files.into_iter().collect(),
            note: subjects.join("\n"),
            ..LandedWork::default()
        },
        fresh: false,
        pressure: None,
        defer_successor: true,
        test_only_files: Vec::new(),
        harness_files: Vec::new(),
        switch_on: Vec::new(),
        retire: Vec::new(),
        still_failing: Vec::new(),
        gate_failures: Vec::new(),
        cloud_gate: None,
        release: None,
        restores_revert: restores_revert(conn, check, ticket, &tip),
    };
    match crate::routes::dispatch::landed(conn, &landed, now, &check.config.test_paths) {
        Ok(_) => Ok(true),
        // The ticket was already closed or reassigned while we checked staging.
        Err(response) if response.status == 409 => Ok(true),
        Err(response) => Err(StoreError::Invalid(format!(
            "recording staging landing for {ticket} failed with status {}",
            response.status
        ))),
    }
}

/// For a ticket a tip round reverted, whether `tip` holds the reverted change again (see
/// `ignite_core::protocol::reverted`); `None` for any other ticket. The search for a revert of
/// the revert starts at the revert commit, which any restoring commit follows. A failure to
/// tell counts as not restored, which leaves the ticket open with its mark.
fn restores_revert(
    conn: &Connection,
    check: &StagingCheck<'_>,
    ticket: &TicketId,
    tip: &Commit,
) -> Option<bool> {
    let loaded = ignite_store::hub::tickets::load(conn, ticket.as_str()).ok()??;
    let mark = ignite_core::protocol::reverted::Mark::of(&loaded.metadata)?;
    let git = ignite_git::GitCli {
        repo: check.config.repo.clone(),
        remote: check.config.remote.clone(),
    };
    Some(mark.restored_by(&git, &mark.revert, tip).unwrap_or(false))
}
