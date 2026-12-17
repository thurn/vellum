//! Restores repair ownership for switched-off regression checks that their family's listings
//! still require, when no active ticket owns them.
//!
//! A check switched off by upkeep or flaky triage runs in no tip round, so once its ticket
//! closes (for example with `--allow-off-checks` or an erroneous close), nothing can fail the
//! check to reopen it. Only checks still present in their family's latest listing regain
//! ownership, so deleted or renamed historical check names never cause a flood of tickets.
//!
//! The hub does not know which commit a stored listing came from: any tree on any base stores
//! one when its family's inputs change. On 2026-12-15 a landing deleted `markdown:markdown-format`
//! while tips had failed for six hours, and a worker tree started before the deletion then
//! stored a newer `markdown` listing that still named it. Upkeep filed a ticket to restore a
//! check that no longer existed and held the main branch on it. So when listings were stored
//! after the latest verified tip was first seen, a check counts as required only if every one
//! of them names it: a listing that leaves it out may come from a tree that contains its
//! deletion, which a later verified tip settles. With no such listing, the newest one decides.
//!
//! - Preserves retirements (`regressions.state = 'retired'`, unconfirmed `check_retirements`,
//!   and `retired_names`).
//! - Preserves manual overrides: a check whose latest recorded switch is `off` by an actor
//!   other than upkeep, candidate deferral or a release train stays unowned.
//! - Preserves platform eligibility (`fleet_settings::unavailable_platforms`) and the landings
//!   freeze (`emergency::in_force`).
//! - Groups orphaned checks by `(family, platform)` onto one P1 regression ticket and attaches
//!   new orphans in the same group to an existing open orphan-ownership ticket, so repeated
//!   upkeep passes are idempotent.
//!
//! A release train that switches a check off to ship (`train_unattributed`) files the same kind
//! of ticket through `assign_group` at once, so such a check is never off without an owner.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use serde::Deserialize;
use serde_json::json;

use ignite_core::config::Os;
use ignite_core::manifest::Platforms;
use ignite_core::protocol::hub::CheckState;
use ignite_core::protocol::tickets::{BatchRequest, Operation, Status, TicketFields, TicketType};
use ignite_core::time::Timestamp;
use ignite_store::hub::batch::{self, BatchOutcome};
use ignite_store::hub::{
    check_state, emergency, fleet_settings, listings, retirements, tickets, tips,
};
use ignite_store::{Result, StoreError};

use crate::routes::dispatch::family_platforms;

use super::filing::UPKEEP;
use super::regressions::ADDED_KEY;
use super::train_unattributed::TRAIN_ACTOR;

/// Metadata key marking an open regression ticket that holds orphaned switched-off checks for
/// one family.
const ORPHAN_FAMILY_KEY: &str = "ignite_orphaned_off_family";

/// Prefix used by `ignite_daemon`'s chunked listing storage.
const LISTING_PARTS_HEAD: &str = "ignite-listing-parts ";

/// Actor name used by `ignite_store::hub::candidate_defer` when candidate verification switches
/// a check off automatically.
const CANDIDATE_ACTOR: &str = "candidate";

#[derive(Deserialize)]
struct StoredListing {
    checks: Vec<StoredCheck>,
}

#[derive(Deserialize)]
struct StoredCheck {
    check: String,
}

pub(super) struct Candidate {
    pub(super) name: String,
    pub(super) family: String,
    pub(super) platform: Option<Os>,
    pub(super) had_regression: bool,
}

struct LatestListing {
    /// The checks every listing considered names.
    checks: BTreeSet<String>,
    os: Option<Os>,
}

type ListingCache = BTreeMap<(String, Option<Os>), Option<LatestListing>>;

/// Restores ownership for existing orphaned switched-off regression checks that the latest
/// listings still require, returning any newly filed ticket IDs.
pub(crate) fn restore(conn: &mut Connection, now: Timestamp) -> Result<Vec<String>> {
    if emergency::in_force(conn, now)?.is_some() {
        return Ok(Vec::new());
    }
    let Some((verified_tip, verified_seen)) = latest_verified_tip(conn)? else {
        return Ok(Vec::new());
    };
    let settings = fleet_settings::settings(conn)?;
    let unavailable = fleet_settings::unavailable_platforms(conn, &settings, now)?;
    let candidates = find_orphans(conn, &unavailable, &verified_seen)?;
    if candidates.is_empty() {
        return Ok(Vec::new());
    }
    let mut grouped: BTreeMap<(String, Option<Os>), Vec<Candidate>> = BTreeMap::new();
    for candidate in candidates {
        grouped
            .entry((candidate.family.clone(), candidate.platform))
            .or_default()
            .push(candidate);
    }
    let mut filed = Vec::new();
    for ((family, platform), group) in grouped {
        let mut tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let still_orphaned: Vec<Candidate> = group
            .into_iter()
            .filter(|item| is_still_orphaned(&tx, &item.name).unwrap_or(false))
            .collect();
        if still_orphaned.is_empty() {
            continue;
        }
        let names: Vec<&str> = still_orphaned
            .iter()
            .map(|item| item.name.as_str())
            .collect();
        let (_, created) = assign_group(
            &mut tx,
            &Hold {
                family: &family,
                platform,
                group: &still_orphaned,
                first_bad: &verified_tip,
                why: format!(
                    "These checks in `{family}` are switched off with no open repair ticket, \
                     while the latest listing of `{family}` still requires them:\n\n{}",
                    bullets(&names)
                ),
                attached: format!(
                    "Attached orphaned switched-off check(s) still required by the latest \
                     `{family}` listing: {}.",
                    names.join(", ")
                ),
            },
            now,
        )?;
        tx.commit()?;
        if let Some(id) = created {
            filed.push(id);
        }
    }
    Ok(filed)
}

/// The latest verified tip and when the hub first saw it.
fn latest_verified_tip(conn: &Connection) -> Result<Option<(String, String)>> {
    Ok(conn
        .query_row(
            "SELECT commit_sha, seen FROM tips WHERE state = 'verified'
             ORDER BY seen DESC, commit_sha DESC LIMIT 1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?)
}

fn find_orphans(
    conn: &Connection,
    unavailable: &BTreeSet<Os>,
    verified_seen: &str,
) -> Result<Vec<Candidate>> {
    let mut select = conn.prepare(
        "SELECT c.name, c.family, r.platform, r.check_name IS NOT NULL
         FROM checks c
         LEFT JOIN regressions r ON r.check_name = c.name
         WHERE c.kind = 'regression' AND c.state = 'off'
           AND NOT EXISTS (
               SELECT 1 FROM regressions ro
               JOIN tickets t ON t.id = ro.ticket
               WHERE ro.check_name = c.name
                 AND ro.state IN (?1, ?2)
                 AND t.status != 'closed'
           )
           AND coalesce(r.state, '') != ?3
           AND NOT EXISTS (
               SELECT 1 FROM check_retirements cr
               WHERE cr.check_name = c.name AND cr.evidence = ?4
           )
           AND NOT EXISTS (
               SELECT 1 FROM retired_names rn
               WHERE rn.original = c.name
           )
           AND NOT EXISTS (
               SELECT 1 FROM tickets t, json_each(t.metadata, '$.ignite_checks') j
               WHERE t.status != 'closed' AND j.value = c.name
           )
         ORDER BY c.family, c.name",
    )?;
    let rows = select
        .query_map(
            params![
                tips::OPEN,
                tips::REOPENED,
                tips::RETIRED,
                retirements::CANDIDATE_LISTING
            ],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                    row.get::<_, bool>(3)?,
                ))
            },
        )?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let platforms = family_platforms(conn)?;
    let mut listing_cache = ListingCache::new();
    let mut orphans = Vec::new();
    for (name, family, reg_platform, had_regression) in rows {
        if has_open_flaky_owner(conn, &name)? || is_manual_override(conn, &name)? {
            continue;
        }
        let declared = platforms.get(&family);
        let preferred_os = reg_platform
            .as_deref()
            .and_then(parse_os)
            .or_else(|| declared.and_then(Platforms::only));
        let entry = listing_cache
            .entry((family.clone(), preferred_os))
            .or_insert_with(|| {
                required_listing(conn, &family, preferred_os, verified_seen)
                    .ok()
                    .flatten()
            });
        let Some(latest) = entry.as_ref() else {
            continue;
        };
        if !latest.checks.contains(&name) {
            continue;
        }
        // A Mac listing used to restrict portable repairs to Macs. Only a recorded
        // failure can pin a portable check. Keep the listing OS as a fallback for
        // platform-specific checks and families without a published declaration.
        let platform = match declared {
            Some(platforms) if platforms.is_any() => preferred_os,
            _ => preferred_os.or(latest.os),
        };
        if platform.is_some_and(|os| unavailable.contains(&os)) {
            continue;
        }
        orphans.push(Candidate {
            name,
            family,
            platform,
            had_regression,
        });
    }
    Ok(orphans)
}

fn is_still_orphaned(tx: &Transaction<'_>, check: &str) -> Result<bool> {
    if check_state::state(tx, check)? != Some(CheckState::Off) {
        return Ok(false);
    }
    let owned: bool = tx.query_row(
        "SELECT EXISTS (
             SELECT 1 FROM regressions r
             JOIN tickets t ON t.id = r.ticket
             WHERE r.check_name = ?1
               AND (r.state = ?4 OR (r.state IN (?2, ?3) AND t.status != 'closed'))
         ) OR EXISTS (
             SELECT 1 FROM check_retirements cr
             WHERE cr.check_name = ?1 AND cr.evidence = ?5
         ) OR EXISTS (
             SELECT 1 FROM tickets t, json_each(t.metadata, '$.ignite_checks') j
             WHERE t.status != 'closed' AND j.value = ?1
         )",
        params![
            check,
            tips::OPEN,
            tips::REOPENED,
            tips::RETIRED,
            retirements::CANDIDATE_LISTING
        ],
        |row| row.get(0),
    )?;
    if owned || has_open_flaky_owner(tx, check)? || is_manual_override(tx, check)? {
        return Ok(false);
    }
    Ok(true)
}

fn has_open_flaky_owner(conn: &Connection, check: &str) -> Result<bool> {
    let Some(ticket) = check_state::flaky_ticket(conn, check)? else {
        return Ok(false);
    };
    Ok(tickets::load(conn, &ticket)?.is_some_and(|t| t.status != Status::Closed))
}

/// True when the latest recorded switch for `check` turned it off by an actor other than upkeep,
/// candidate deferral or a release train (an explicit manual override).
fn is_manual_override(conn: &Connection, check: &str) -> Result<bool> {
    let latest: Option<(String, String)> = conn
        .query_row(
            "SELECT state, actor FROM check_state_changes
             WHERE check_name = ?1 ORDER BY id DESC LIMIT 1",
            [check],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    Ok(matches!(
        latest,
        Some((state, actor))
            if state == "off"
                && actor != UPKEEP.actor
                && actor != CANDIDATE_ACTOR
                && actor != TRAIN_ACTOR
    ))
}

/// The checks of `family` that its listings still require, on one operating system (a machine
/// on `preferred_os` when one listed the family, else the newest listing's). These are the
/// checks every listing of that operating system stored at or after `verified_seen` names, or,
/// when none was stored since, the checks of the newest listing. Chunked listings are
/// reassembled. `None` when the family has no listing that can be read.
fn required_listing(
    conn: &Connection,
    family: &str,
    preferred_os: Option<Os>,
    verified_seen: &str,
) -> Result<Option<LatestListing>> {
    let mut select = conn.prepare(
        "SELECT l.hash, coalesce(m.os, ''), l.at
         FROM listings l
         LEFT JOIN machines m ON m.id = l.machine
         WHERE l.family = ?1
         ORDER BY l.at DESC, l.rowid DESC",
    )?;
    let rows = select
        .query_map([family], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let chosen = preferred_os
        .and_then(|os| {
            rows.iter()
                .find(|(_, machine_os, _)| machine_os == os.as_str())
        })
        .or_else(|| rows.first());
    let Some((newest, machine_os, _)) = chosen else {
        return Ok(None);
    };
    let mut recent: Vec<&str> = rows
        .iter()
        .filter(|(_, os, at)| os == machine_os && at.as_str() >= verified_seen)
        .map(|(hash, _, _)| hash.as_str())
        .collect();
    if recent.is_empty() {
        recent.push(newest);
    }
    let mut required: Option<BTreeSet<String>> = None;
    for hash in recent {
        let Some(text) = load_listing_text(conn, family, hash)? else {
            return Ok(None);
        };
        let Ok(parsed) = serde_json::from_str::<StoredListing>(&text) else {
            return Ok(None);
        };
        let listed: BTreeSet<String> = parsed.checks.into_iter().map(|item| item.check).collect();
        required = Some(match required {
            None => listed,
            Some(so_far) => so_far.intersection(&listed).cloned().collect(),
        });
    }
    Ok(required.map(|checks| LatestListing {
        checks,
        os: parse_os(machine_os),
    }))
}

fn load_listing_text(conn: &Connection, family: &str, hash: &str) -> Result<Option<String>> {
    let Some(text) = listings::get(conn, family, hash)? else {
        return Ok(None);
    };
    let Some(count) = text
        .strip_prefix(LISTING_PARTS_HEAD)
        .and_then(|rest| rest.trim().parse::<usize>().ok())
    else {
        return Ok(Some(text));
    };
    let mut whole = String::new();
    for index in 0..count {
        let part_family = format!("{family}#part{index}");
        let Some(part) = listings::get(conn, &part_family, hash)? else {
            return Ok(None);
        };
        whole.push_str(&part);
    }
    Ok(Some(whole))
}

/// A group of switched-off checks of one family and platform to hold on a restore ticket.
pub(super) struct Hold<'a> {
    pub(super) family: &'a str,
    pub(super) platform: Option<Os>,
    pub(super) group: &'a [Candidate],
    /// The commit recorded as the first bad and last good one of a new regression row.
    pub(super) first_bad: &'a str,
    /// Why the checks are off, naming them: the opening of a new ticket's body.
    pub(super) why: String,
    /// The comment that attaches the checks to an existing open restore ticket.
    pub(super) attached: String,
}

/// A bulleted list of check names in backticks.
pub(super) fn bullets(names: &[&str]) -> String {
    names
        .iter()
        .map(|name| format!("- `{name}`"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Whether `check` has a row in `regressions`, which a hold updates instead of inserting.
pub(super) fn has_regression(conn: &Connection, check: &str) -> Result<bool> {
    Ok(conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM regressions WHERE check_name = ?1)",
        [check],
        |row| row.get(0),
    )?)
}

/// Attach `hold`'s checks to the open restore ticket of their family and platform, filing one
/// ("Restore disabled check ...") when there is none. Returns the ticket that holds them, and
/// its ID again when this filed it.
pub(super) fn assign_group(
    tx: &mut Transaction<'_>,
    hold: &Hold<'_>,
    now: Timestamp,
) -> Result<(String, Option<String>)> {
    let Hold {
        family,
        platform,
        group,
        first_bad: verified_tip,
        ..
    } = *hold;
    let names: Vec<&str> = group.iter().map(|item| item.name.as_str()).collect();
    let existing = find_open_group_ticket(tx, family, platform)?;
    let (ticket_id, created) = if let Some(id) = existing {
        let request = BatchRequest {
            preconditions: Vec::new(),
            ops: vec![
                Operation::Update {
                    id: id.clone(),
                    set: None,
                    add_labels: Vec::new(),
                    remove_labels: Vec::new(),
                    set_meta: BTreeMap::from([(ADDED_KEY.to_owned(), json!(now.to_string()))]),
                    unset_meta: Vec::new(),
                },
                Operation::Comment {
                    id: id.clone(),
                    text: hold.attached.clone(),
                },
            ],
        };
        apply_batch(tx, &request, now)?;
        (id, None)
    } else {
        let title = if names.len() == 1 {
            format!("Restore disabled check {}", names[0])
        } else {
            format!("Restore {} disabled checks in {family}", names.len())
        };
        let body = format!(
            "{}\n\n\
             Verify each check on an eligible host, repair any failure, and let `ignite land` \
             run it in the gate and switch it back on once it passes. If a check was deleted, \
             or is no longer wanted, land with `--retire-check`.",
            hold.why
        );
        let mut metadata = BTreeMap::new();
        metadata.insert(ORPHAN_FAMILY_KEY.to_owned(), json!(family));
        metadata.insert(ADDED_KEY.to_owned(), json!(now.to_string()));
        let request = BatchRequest {
            preconditions: Vec::new(),
            ops: vec![Operation::Create {
                fields: TicketFields {
                    title: Some(title),
                    status: Some(Status::Open),
                    body: Some(body),
                    ticket_type: Some(TicketType::Bug),
                    priority: Some(1),
                    labels: Some(vec!["regression".to_owned(), format!("check:{family}")]),
                    metadata: Some(metadata),
                    needs_os: Some(platform),
                    fallback: Some(true),
                    ..TicketFields::default()
                },
                parent: None,
                deps: Vec::new(),
                request_key: None,
            }],
        };
        let created_ids = apply_batch(tx, &request, now)?;
        let id = created_ids.into_iter().next().ok_or_else(|| {
            StoreError::Invalid("creating an orphan-ownership ticket returned no id".into())
        })?;
        (id.clone(), Some(id))
    };

    // Match tips::regression. An empty string records a portable check, while NULL
    // lets verification infer a platform from the ticket for legacy regressions.
    let platform_text = platform.map(Os::as_str).unwrap_or_default();
    for item in group {
        if item.had_regression {
            tx.execute(
                "UPDATE regressions
                 SET ticket = ?1, state = ?2, platform = ?3
                 WHERE check_name = ?4",
                params![ticket_id, tips::REOPENED, platform_text, item.name],
            )?;
        } else {
            tx.execute(
                "INSERT INTO regressions
                   (check_name, ticket, first_bad, last_good, platform, state)
                 VALUES (?1, ?2, ?3, ?3, ?4, ?5)",
                params![
                    item.name,
                    ticket_id,
                    verified_tip,
                    platform_text,
                    tips::OPEN
                ],
            )?;
        }
    }
    Ok((ticket_id, created))
}

fn find_open_group_ticket(
    tx: &Transaction<'_>,
    family: &str,
    platform: Option<Os>,
) -> Result<Option<String>> {
    let platform_text = platform.map(Os::as_str);
    Ok(tx
        .query_row(
            "SELECT id FROM tickets
             WHERE status != 'closed'
               AND json_extract(metadata, '$.ignite_orphaned_off_family') = ?1
               AND coalesce(needs_os, '') = coalesce(?2, '')
             ORDER BY created_at ASC, id ASC LIMIT 1",
            params![family, platform_text],
            |row| row.get(0),
        )
        .optional()?)
}

fn apply_batch(
    tx: &mut Transaction<'_>,
    request: &BatchRequest,
    now: Timestamp,
) -> Result<Vec<String>> {
    match batch::apply_in(tx, request, UPKEEP.actor, UPKEEP.machine, now)? {
        BatchOutcome::Applied(reply) => Ok(reply
            .results
            .into_iter()
            .map(|result| result.id.to_string())
            .collect()),
        BatchOutcome::Conflict(conflict) => Err(StoreError::Rejected(format!(
            "restoring orphaned off-check ownership conflicted at operation {}",
            conflict.failed
        ))),
    }
}

fn parse_os(text: &str) -> Option<Os> {
    match text {
        "macos" => Some(Os::Macos),
        "windows" => Some(Os::Windows),
        "linux" => Some(Os::Linux),
        _ => None,
    }
}
