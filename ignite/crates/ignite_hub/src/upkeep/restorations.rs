//! Settles the revert mark of a ticket whose change is already back.
//!
//! A release train that excludes a landing reopens its ticket with a mark
//! ([`ignite_core::protocol::reverted`]). A landing of that ticket clears the mark, but another
//! ticket's landing can be nominated as the replacement, and then nothing did: on December 29,
//! 2026 two cloud workers, one after the other, were sent to a ticket whose menus had shipped on
//! release train 65. Each found nothing to land, had `ignite close` refused because of the mark,
//! and released the ticket.
//!
//! Each upkeep pass looks at every marked ticket that no worker holds:
//!
//! - The ticket closes when the change is proved restored ([`prove`]): a later train verified the
//!   replacement against the original failing checks and shipped, and git finds the ticket's own
//!   commits and the replacement's commits both on the release branch and on the staging branch.
//! - Without that proof, a ticket whose worker was refused a close
//!   (`Release::restoration_refused`) goes to a justiciar at once. The release already keeps it
//!   from the pool, so no second worker repeats the first one's search.
//! - Any other marked ticket is left for a worker to repair.

use ignite_core::ids::Commit;
use ignite_core::protocol::tickets::{REVERTED_KEY, Status, Ticket};
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::{Disposition, LandingGroup};
use ignite_store::hub::train::restoration::{self, Shipped};
use ignite_store::hub::{findings, fleet, releases, tickets};
use ignite_store::{Result, StoreError};
use rusqlite::{Connection, Transaction, TransactionBehavior};
use serde::de::DeserializeOwned;

use super::{justiciar, train_repairs};
use crate::routes::dispatch::{closing, is_landing_retry};
use crate::staging_landings::{StagingCheck, StagingRepo};

/// The newest commits of the two branches a change must be on.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Tips {
    release: Commit,
    staging: Commit,
}

impl Tips {
    fn fetch(repo: &StagingRepo) -> Result<Self> {
        let tip = |branch: &str| {
            ignite_git::refs::remote_tip(&repo.repo, &repo.remote, branch)
                .map_err(|e| StoreError::Invalid(format!("reading {branch}: {e}")))
        };
        Ok(Self {
            release: tip(&repo.master)?,
            staging: tip(&repo.staging)?,
        })
    }
}

/// What showed that a ticket's change is restored. [`close`] checks that all of it still holds.
struct Proof {
    repo: StagingRepo,
    ticket: Ticket,
    shipped: Shipped,
    tips: Tips,
}

enum Finding {
    Restored(Box<Proof>),
    /// Why the change cannot be proved restored.
    Unproven(String),
}

/// Closes the marked tickets whose change is proved restored, and sends those whose worker was
/// refused a close to a justiciar. A ticket that fails leaves the others to be settled.
pub(super) fn settle(
    conn: &mut Connection,
    staging: Option<&mut StagingCheck<'_>>,
    now: Timestamp,
) -> Result<()> {
    let repo = staging.map(|check| check.config().clone());
    let mut failed = Ok(());
    for id in marked(conn)? {
        if let Err(error) = settle_one(conn, repo.as_ref(), &id, now)
            && failed.is_ok()
        {
            failed = Err(StoreError::Invalid(format!("{id}: {error}")));
        }
    }
    failed
}

fn marked(conn: &Connection) -> Result<Vec<String>> {
    Ok(conn
        .prepare(
            "SELECT id FROM tickets WHERE status = 'open' AND assignee IS NULL
             AND json_type(metadata, '$.' || ?1) = 'object' ORDER BY id",
        )?
        .query_map([REVERTED_KEY], |row| row.get(0))?
        .collect::<rusqlite::Result<_>>()?)
}

fn settle_one(
    conn: &mut Connection,
    repo: Option<&StagingRepo>,
    id: &str,
    now: Timestamp,
) -> Result<()> {
    let Some(ticket) = tickets::load(conn, id)? else {
        return Ok(());
    };
    // A finished repair waits for landings to reopen, so its worker still has work to land.
    if is_landing_retry(&ticket) {
        return Ok(());
    }
    let why = match prove(conn, repo, ticket.clone())? {
        // When something changed meanwhile, the next pass looks at the ticket afresh.
        Finding::Restored(proof) => match close(conn, &proof, now) {
            Ok(_) => return Ok(()),
            // The store has its own reasons to keep a ticket open, such as a commit it still owes
            // the staging branch, and they do not go away by themselves.
            Err(StoreError::Rejected(why)) => why,
            Err(error) => return Err(error),
        },
        Finding::Unproven(why) => why,
    };
    let counted = releases::of(conn, id)?;
    if counted.restoration_refused() {
        recover(conn, &ticket, &counted, &why, now)?;
    }
    Ok(())
}

/// Whether `ticket`'s excluded change is on the release branch and on the staging branch again.
fn prove(conn: &Connection, repo: Option<&StagingRepo>, ticket: Ticket) -> Result<Finding> {
    let unproven = |why: &str| Ok(Finding::Unproven(why.to_owned()));
    let (Some(group), Some(excluded)) = (
        recorded::<LandingGroup>(&ticket, "group"),
        recorded::<Disposition>(&ticket, "decision"),
    ) else {
        return unproven("no release train excluded this change, so none has verified it since");
    };
    let shipped = restoration::shipped(conn, excluded.pin.train, &group.receipt, &ticket.id)?;
    let Some(shipped) = shipped else {
        return unproven(
            "no later release train has verified a replacement for this change and shipped it",
        );
    };
    let Some(repo) = repo else {
        return unproven("this hub has no checkout in which to look for the change");
    };
    if holds_off_checks(conn, &ticket)? {
        return unproven("the ticket holds switched-off checks, which nothing runs");
    }
    let tips = Tips::fetch(repo)?;
    let head = &shipped.decision.pin.head;
    let git = |e: ignite_core::traits::Error| StoreError::Invalid(e.to_string());
    if !ignite_git::refs::is_ancestor(&repo.repo, head, &tips.release).map_err(git)? {
        return Ok(Finding::Unproven(format!(
            "`{}` no longer contains {head}, the release that verified the replacement",
            repo.master
        )));
    }
    let commits: Vec<Commit> = group
        .commits
        .iter()
        .chain(&shipped.replacement)
        .cloned()
        .collect();
    for (branch, tip) in [
        (&repo.master, &tips.release),
        (&repo.staging, &tips.staging),
    ] {
        let missing = ignite_git::restored::first_missing(&repo.repo, tip, &commits);
        if let Some(commit) = missing.map_err(git)? {
            return Ok(Finding::Unproven(format!(
                "the files of `{branch}` at {tip} do not hold the change of {commit} as it \
                 landed. It was removed, or later work rewrote the same lines"
            )));
        }
    }
    Ok(Finding::Restored(Box::new(Proof {
        repo: repo.clone(),
        ticket,
        shipped,
        tips,
    })))
}

fn recorded<T: DeserializeOwned>(ticket: &Ticket, key: &str) -> Option<T> {
    let value = ticket.metadata.get(REVERTED_KEY)?.get(key)?;
    serde_json::from_value(value.clone()).ok()
}

/// Closes the ticket of `proof` and clears its mark. Returns `false`, changing nothing, when any
/// part of the proof no longer holds: a branch moved, the ticket changed or was claimed, or a
/// train decided about the change again.
fn close(conn: &mut Connection, proof: &Proof, now: Timestamp) -> Result<bool> {
    let repo = &proof.repo;
    if Tips::fetch(repo)? != proof.tips {
        return Ok(false);
    }
    let mut tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if !still_holds(&tx, proof)? {
        return Ok(false);
    }
    let id = proof.ticket.id.as_str();
    let decision = &proof.shipped.decision;
    let replacement = decision
        .verified_replacement
        .as_ref()
        .unwrap_or(&decision.source);
    let reason = format!(
        "The change is back. Release train {} verified {replacement} against the checks that had \
         failed and shipped it. The files of `{}` at {} and of `{}` at {} hold this ticket's \
         commits and that replacement, so nothing is left to land.",
        decision.pin.train.0, repo.master, proof.tips.release, repo.staging, proof.tips.staging,
    );
    fleet::release_reservation(&tx, id)?;
    train_repairs::apply(&mut tx, closing::closing(&proof.ticket, &reason), now)?;
    findings::close_ticket(&tx, id, now)?;
    tx.commit()?;
    Ok(true)
}

fn still_holds(tx: &Transaction<'_>, proof: &Proof) -> Result<bool> {
    let old = &proof.ticket;
    let Some(ticket) = tickets::load(tx, old.id.as_str())? else {
        return Ok(false);
    };
    let decision = &proof.shipped.decision;
    let excluded = recorded::<Disposition>(&ticket, "decision").map(|d| d.pin.train);
    let shipped = match excluded {
        Some(train) => restoration::shipped(tx, train, &decision.source, &ticket.id)?,
        None => None,
    };
    Ok(ticket.version == old.version
        && ticket.status == Status::Open
        && ticket.assignee.is_none()
        && shipped.as_ref() == Some(&proof.shipped)
        && !holds_off_checks(tx, &ticket)?)
}

/// Whether `ticket` must still fix a switched-off check. Nothing runs such a check, so closing its
/// ticket would leave the check off with no owner.
fn holds_off_checks(conn: &Connection, ticket: &Ticket) -> Result<bool> {
    closing::unproven_off_checks(conn, ticket.id.as_str())
        .map(|off| !off.is_empty())
        .map_err(|r| StoreError::Invalid(String::from_utf8_lossy(&r.body).into_owned()))
}

/// Files the justiciar ticket for a change that its worker says is back and that the hub cannot
/// prove is.
fn recover(
    conn: &mut Connection,
    ticket: &Ticket,
    counted: &releases::Releases,
    why: &str,
    now: Timestamp,
) -> Result<()> {
    let Some(refused) = counted
        .releases
        .iter()
        .rfind(|release| release.cause == releases::RESTORATION_REFUSED)
    else {
        return Ok(());
    };
    let id = &ticket.id;
    let note = format!("> {}\n", refused.note.trim_end().replace('\n', "\n> "));
    let title = format!("{id} may already be restored: {}", ticket.title);
    let body = format!(
        "A worker found nothing left to land for {id} (\"{}\"), but `ignite close` refused because \
         the ticket still carries the mark of a revert. The hub could not prove that the change is \
         back: {why}. It is offered to no other worker, who would find the same.\n\n\
         Released by {} at {}:\n\n{note}\n\
         Read `ignite guide justiciar`. Compare the ticket's commits, and the fix for the checks \
         that failed, with the release branch and the staging branch. If both branches hold them, \
         run `ignite start {id}` and `ignite close -m \"<reason>\" --abandon-reverted \"<why>\"`, \
         and say in it which commits you compared. If something is missing, write what is missing \
         into the body of {id}. That change, or closing this ticket, lets the pool take {id} \
         again.",
        ticket.title, refused.session, refused.at,
    );
    justiciar::file_held_back(conn, id.as_str(), refused.session.clone(), title, body, now)?;
    Ok(())
}

#[cfg(test)]
#[path = "restorations_tests.rs"]
mod tests;
