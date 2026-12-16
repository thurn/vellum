//! A ticket when a landed change to Ignite's own source has not reached the release ref.
//!
//! Daemons and the hub run the executable built from the release ref, so a fix to Ignite does
//! nothing until the ref holds it. A fleet landing moves the ref itself right after its push; a
//! cloud landing, whose Git identity may not push the ref, names its commit for the hub to queue,
//! and a fleet daemon publishes the queue within a minute (`routes::dispatch_release_queue`).
//!
//! On 2026-12-13 at 7:13 PM PT a cloud session landed the fix that groups a cloud landing's
//! baseline verifications onto one ticket, while the hub was at its limit on filing tickets by
//! itself because one landing had asked for 18 verifications. The landing queued no release, so
//! the hub kept running the old code until a fleet landing moved the ref at 9:26 PM PT. At
//! 8:04 PM PT another cloud landing's failures filed eight verification tickets one per check,
//! and the limit was reached a second time. No cloud landing of Ignite's source had queued its
//! release since December 11, and nothing said so: each one waited, unnoticed, for the next
//! fleet landing of Ignite's source.
//!
//! [`file`] lists each landing of the last day that changed Ignite's released source
//! ([`ignite_core::release_source::ignite_change`]), is on `staging`, and that the release ref
//! still lacks [`RELEASE_LAG_SECONDS`] after it landed. When there is one, it files a single
//! ticket naming them, or adds a newly lagging landing to the open one. A worker closes it once
//! the release holds them and the reason is fixed or explained.

use std::fmt::Write as _;

use rusqlite::Connection;

use ignite_core::ids::Commit;
use ignite_core::protocol::hub::release_queue::RELEASE_PENDING;
use ignite_core::protocol::tickets::{LandedWork, TicketFields, TicketType};
use ignite_core::release_source::{Source, ignite_change};
use ignite_core::time::Timestamp;
use ignite_store::hub::{meta, train};
use ignite_store::{Result, StoreError};

use super::filing::{self, Filed, Filing, UPKEEP};
use super::parse_time;
use super::signature::Signature;
use crate::staging_landings::{ReleaseRef, StagingCheck};

/// The signature category of the ticket, whose subject is the release ref.
pub const CATEGORY: &str = "release-lag";

/// How long a landing of Ignite's source may wait for the release ref: 30 minutes. A fleet
/// landing moves the ref seconds after its push, a queued cloud release is published within a
/// minute, and a daemon builds and restarts into a release within a few more, so half an hour
/// is a fault rather than a release on its way.
pub const RELEASE_LAG_SECONDS: f64 = 30.0 * 60.0;

/// Landings older than this are not compared with the release ref: one day. The ticket is about
/// a fix that is not running now, and a day is long past the time any of them would be noticed.
const HORIZON_SECONDS: f64 = 86_400.0;

/// One landing the release ref lacks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unreleased {
    pub ticket: String,
    pub commit: Commit,
    pub landed_at: Timestamp,
    /// The landing ran in a cloud session, so a fleet machine had to publish it.
    pub cloud: bool,
    /// The hub still has the commit queued for a fleet machine to publish.
    pub queued: bool,
}

/// Files or updates the release-lag ticket when the release ref lacks a landing of Ignite's
/// source older than [`RELEASE_LAG_SECONDS`]. Nothing is filed for a repository without a
/// release ref.
pub fn file(
    conn: &mut Connection,
    check: &mut StagingCheck<'_>,
    now: Timestamp,
) -> Result<Vec<Filed>> {
    let Some(release) = check.config().release.clone() else {
        return Ok(Vec::new());
    };
    let candidates = landings(conn, now)?;
    // The hub can lag even when every landing has reached the release ref.
    let active = train::status(conn)?.active;
    if candidates.is_empty() && active.is_none() {
        return Ok(Vec::new());
    }
    let repo = check.config().repo.clone();
    let git =
        |e: ignite_core::traits::Error| StoreError::Invalid(format!("reading the release: {e}"));
    let tip = match ignite_git::refs::remote_tip(&repo, &check.config().remote, &release.name) {
        Ok(tip) => tip,
        Err(ignite_core::traits::Error::NotFound(_)) => return Ok(Vec::new()),
        Err(error) => return Err(git(error)),
    };
    if let Some(record) = active {
        let behind = match meta::hub_version(conn)? {
            Some(hub)
                if hub != tip
                    && !ignite_git::holds::holds_changes(
                        &repo,
                        &hub,
                        &tip,
                        ignite_core::release_source::SOURCE,
                    )
                    .map_err(git)? =>
            {
                Some((hub, tip.clone()))
            }
            _ => None,
        };
        train::observe_hub(conn, record.pin.train, behind, now)?;
    }
    if candidates.is_empty() {
        return Ok(Vec::new());
    }
    // Fetching `staging` brings every landed commit into the hub's checkout.
    let Some(staging) = check.tip()? else {
        return Ok(Vec::new());
    };
    let mut lagging = Vec::new();
    for landing in candidates {
        // A commit `staging` does not hold was replaced, and its landing is not the one to
        // release.
        if ignite_git::refs::is_ancestor(&repo, &landing.commit, &staging).map_err(git)?
            && !ignite_git::refs::is_ancestor(&repo, &landing.commit, &tip).map_err(git)?
        {
            lagging.push(landing);
        }
    }
    let Some(newest) = lagging.iter().max_by_key(|landing| landing.landed_at) else {
        return Ok(Vec::new());
    };
    let filing = Filing {
        signature: Signature::of_subject(&release.name, CATEGORY),
        evidence: newest.commit.to_string(),
        fields: TicketFields {
            title: Some(format!(
                "{} lacks {} landed change{} to Ignite",
                release.name,
                lagging.len(),
                if lagging.len() == 1 { "" } else { "s" }
            )),
            body: Some(body(&check.config().remote, &release, &tip, &lagging, now)),
            ticket_type: Some(TicketType::Bug),
            priority: Some(1),
            labels: Some(vec!["needs:fleet".to_owned(), "tier:high".to_owned()]),
            ..TicketFields::default()
        },
        deps: Vec::new(),
        released: true,
        person: false,
        any_machine: true,
    };
    Ok(vec![filing::file(conn, UPKEEP, &filing, now)?])
}

/// The landings of the last [`HORIZON_SECONDS`] that changed Ignite's released source and landed
/// more than [`RELEASE_LAG_SECONDS`] ago, oldest first.
fn landings(conn: &Connection, now: Timestamp) -> Result<Vec<Unreleased>> {
    let horizon = now.plus_seconds(-HORIZON_SECONDS);
    // The text bound only narrows the scan, a day wider than needed so that no difference in
    // how a time was written can leave a landing out; the parsed times decide.
    let mut select = conn.prepare_cached(
        "SELECT id, landed_at, landed, machine, json_extract(metadata, ?2) FROM tickets
         WHERE landed_at IS NOT NULL AND landed IS NOT NULL AND landed_at > ?1",
    )?;
    let rows = select
        .query_map(
            rusqlite::params![
                now.plus_seconds(-2.0 * HORIZON_SECONDS).to_string(),
                format!("$.{RELEASE_PENDING}")
            ],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, Option<String>>(3)?,
                    row.get::<_, Option<String>>(4)?,
                ))
            },
        )?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut found = Vec::new();
    for (ticket, landed_at, landed, machine, pending) in rows {
        let landed_at = parse_time(&landed_at)?;
        let age = now.seconds_since(landed_at);
        if landed_at < horizon || age < RELEASE_LAG_SECONDS {
            continue;
        }
        let Ok(work) = serde_json::from_str::<LandedWork>(&landed) else {
            continue;
        };
        let source = Source::ignite("");
        if !work.files.iter().any(|file| ignite_change(source, file)) {
            continue;
        }
        let Some(commit) = work.commits.last().cloned() else {
            continue;
        };
        found.push(Unreleased {
            ticket,
            commit,
            landed_at,
            cloud: machine.is_some_and(|machine| {
                machine.starts_with(ignite_core::config::CLOUD_MACHINE_PREFIX)
            }),
            queued: pending.is_some(),
        });
    }
    found.sort_by_key(|landing| landing.landed_at);
    Ok(found)
}

fn body(
    remote: &str,
    release: &ReleaseRef,
    tip: &Commit,
    lagging: &[Unreleased],
    now: Timestamp,
) -> String {
    let ReleaseRef {
        name: release,
        family,
    } = release;
    let mut text = format!(
        "These landings changed Ignite's released source, but {release} (at {}) does not hold \
         them, so the hub and the daemons still run code without them:\n\n",
        short(tip)
    );
    for landing in lagging {
        let how = match (landing.cloud, landing.queued) {
            (true, true) => {
                "a cloud landing whose release the hub still has queued: no fleet daemon has published it"
            }
            (true, false) => {
                "a cloud landing that queued no release: its `release` line said why, usually that the release family did not pass on it"
            }
            (false, _) => {
                "a fleet landing that did not move the release: its `release` line said why"
            }
        };
        let _ = writeln!(
            text,
            "- {} landed {} at {}, {:.0} minutes ago: {how}.",
            landing.ticket,
            short(&landing.commit),
            landing.landed_at,
            now.seconds_since(landing.landed_at) / 60.0,
        );
    }
    let newest = lagging
        .iter()
        .max_by_key(|landing| landing.landed_at)
        .map_or_else(String::new, |landing| landing.commit.to_string());
    let _ = write!(
        text,
        "\nWhat to do: on a fleet machine, check out {newest} in a clean tree and run the \
         `{family}` family there. If it passes, publish it with \
         `git push {remote} {newest}:{release}`, which every daemon builds and restarts into. \
         If it fails, fix the failure and land the fix, which moves {release} itself. Then find \
         why the landing left {release} behind and fix that cause, or record why it was right to: \
         a cloud landing whose `{family}` family passed must queue its commit for the fleet. \
         Close this ticket once {release} holds every landing listed here."
    );
    text
}

fn short(commit: &Commit) -> &str {
    let text = commit.as_str();
    &text[..text.len().min(10)]
}

#[cfg(test)]
#[path = "release_lag_tests.rs"]
mod tests;
