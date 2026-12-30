//! Own a train failure from its first confirmed verdict through repair or deferral.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fmt::Write as _;

use ignite_core::config::Os;
use ignite_core::ids::{CheckName, TicketId};
use ignite_core::protocol::hub::{ResultKey, TrainFailure, TrainRegression};
use ignite_core::protocol::tickets::{
    BatchRequest, Operation, Status, Ticket, TicketFields, TicketType,
};
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::{
    Evidence, LandingGroup, Operation as TrainOperation, OwedState, Phase, Record,
};
use ignite_store::hub::{
    batch::{self, BatchOutcome},
    candidate_round, fleet, tickets, train,
    train::repairs::{self, Cause, Repair, Sighting},
    train::settled::{self, complete},
};
use ignite_store::{Result, StoreError};
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior};
use serde_json::{Value, json};

use super::filing::{self, Author, Change, Filed, UPKEEP};
use super::train_culprits;
use super::train_provisional;
use super::train_silent::{self, Fleet};
use crate::routes::dispatch::set_columns;

pub(super) fn file(
    conn: &mut Connection,
    author: Author,
    request: &TrainRegression,
    now: Timestamp,
) -> Result<Filed> {
    let mut tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let (train, operation) = train::authorize(&tx, &request.lease, now)?;
    let ((Phase::Verifying, TrainOperation::Verify(platform))
    | (Phase::Repairing, TrainOperation::Attribute(platform))) = (train.phase, operation)
    else {
        return Err(reject(
            "the train regression requires a current verification or attribution lease",
        ));
    };
    if request.lease.writer.as_str() != author.machine {
        return Err(reject("the caller cannot report failures for this train"));
    }
    let mut sighting = Sighting {
        pin: train.pin.clone(),
        platform,
        result: None,
        attribution: None,
        infrastructure: None,
        no_verdict: false,
        listing_output: None,
    };
    let mut group = None;
    match &request.failure {
        TrainFailure::Check { result, report } => {
            if train.phase == Phase::Verifying && !settled::repairable(&tx, &train, now)? {
                return Err(reject(
                    "the train generation has checks without a verdict; report its failures \
                     once it is repairing",
                ));
            }
            if report.check != result.check
                || report.platform != result.platform
                || report.detected_at.as_ref() != Some(&train.pin.head)
                || !train::failures(&tx, &train.pin)?
                    .iter()
                    .any(|e| e.platform == platform && e.failed.contains(result))
            {
                return Err(reject(
                    "the report does not match a failing result on this train head",
                ));
            }
            if let Some(culprit) = &report.caused_by {
                group = Some(train::groups(&tx, train.pin.train)?.into_iter().find(|g| {
                    g.commits.contains(&report.first_bad)
                        && g.tickets.iter().any(|(id, _)| id == culprit)
                }).ok_or_else(|| reject("the attributed commit and ticket do not belong to the same train landing"))?);
            }
            sighting.result = Some(result.clone());
            sighting.attribution = Some(report.as_ref().clone());
        }
        TrainFailure::Infrastructure { detail } => sighting.infrastructure = Some(detail.clone()),
    }
    let mut owners = repairs::owners(&tx, train.pin.train)?;
    let before = owners.clone();
    let filed = assign(&mut tx, &train, &mut owners, sighting, group.as_ref(), now)?;
    train_provisional::queue_joined(&mut tx, &before, &owners, now)?;
    tx.commit()?;
    Ok(filed)
}

/// A verifier can report a local failure before the last peer listing arrives.
/// Older verifiers send only the names, once every missing listing has failed.
fn listing_failures(snapshot: &Evidence) -> impl Iterator<Item = (ResultKey, bool)> {
    snapshot
        .failed_listings
        .iter()
        .chain(
            snapshot
                .listing_failures
                .keys()
                .filter(|name| !snapshot.failed_listings.contains(name)),
        )
        .map(|check| {
            (
                ResultKey {
                    check: check.clone(),
                    hash: snapshot.policy_hash.clone(),
                    platform: Some(snapshot.platform),
                },
                true,
            )
        })
}

/// Returns whether the ticket already owned this failure. A newer verifier
/// can supply output missing from the original report.
fn record_sighting(repair: &mut Repair, sighting: Sighting) -> bool {
    if let Some(seen) = repair.evidence.iter_mut().find(|seen| {
        **seen == sighting
            || (sighting.attribution.is_none()
                && sighting.result.is_some()
                && seen.pin == sighting.pin
                && seen.platform == sighting.platform
                && seen.result == sighting.result)
    }) {
        if sighting.listing_output.is_some() {
            seen.listing_output = sighting.listing_output;
        }
        return true;
    }
    repair.evidence.push(sighting);
    false
}

pub(super) fn pass(conn: &mut Connection, now: Timestamp) -> Result<Vec<Filed>> {
    if train::status(conn)?.active.is_none() && repairs::sealed(conn)?.is_empty() {
        return Ok(Vec::new());
    }
    let mut tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    super::train_shipped::settle(&mut tx, now)?;
    train_provisional::flush_joined(&mut tx, now)?;
    let Some(train) = train::status(&tx)?.active.filter(repairable) else {
        tx.commit()?;
        return Ok(Vec::new());
    };
    let mut owners = repairs::owners(&tx, train.pin.train)?;
    let before = owners.clone();
    let evidence = train::evidence(&tx, &train.pin)?;
    let switched_off: BTreeSet<CheckName> = train::switch_offs::checks(&tx, train.pin.train)?
        .into_iter()
        .collect();
    let mut filed = Vec::new();
    // A failed check is filed as soon as a verifier reports it, even while the generation is
    // still verifying, and each later failure joins the same ticket, so its worker starts at
    // once. With `[train] repair_after_verdicts` the hub still accepts the repair only once the
    // generation has every verdict, so the one repair fixes them all (see `settled`). Checks the
    // verifier gave up on without a verdict join them once the generation is settled, a few per
    // family, because only a repair of the train's own copy can answer them. An unavailable
    // verifier is filed at once below, since without it the generation never settles.
    let settled = settled::repairable(&tx, &train, now)?;
    for snapshot in &evidence {
        let failures = snapshot.failed.iter().map(|result| (result.clone(), false));
        let unanswered = no_verdict_sample(snapshot)
            .into_iter()
            .filter(|_| settled)
            .map(|r| (r.clone(), true));
        let failed_listings = listing_failures(snapshot);
        for (result, no_verdict) in failures.chain(unanswered).chain(failed_listings) {
            if switched_off.contains(&result.check) {
                continue;
            }
            // A missing repair belongs to this snapshot even while integration is catching up.
            let sighting = Sighting {
                pin: train.pin.clone(),
                platform: snapshot.platform,
                listing_output: snapshot
                    .listing_failures
                    .get(&result.check)
                    .map(|failure| failure.output.clone()),
                result: Some(result),
                attribution: None,
                infrastructure: None,
                no_verdict,
            };
            let change = assign(&mut tx, &train, &mut owners, sighting, None, now)?;
            if change.change != Change::Unchanged {
                filed.push(change);
            }
        }
    }
    train_provisional::queue_joined(&mut tx, &before, &owners, now)?;

    let fleet = Fleet::load(&tx)?;
    for (platform, host) in candidate_round::policy(&tx)?
        .into_iter()
        .flat_map(|policy| policy.train_verifiers())
    {
        if evidence
            .iter()
            .any(|e| e.platform == platform && complete(e))
        {
            continue;
        }
        let online = fleet.machines.iter().any(|machine| {
            machine.name.eq_ignore_ascii_case(&host)
                && machine.os == platform.as_str()
                && fleet.available(machine, now)
        });
        if !online {
            let sighting = Sighting {
                pin: train.pin.clone(),
                platform,
                result: None,
                attribution: None,
                infrastructure: Some(format!("The canonical verifier {host} is unavailable.")),
                no_verdict: false,
                listing_output: None,
            };
            let change = assign(&mut tx, &train, &mut owners, sighting, None, now)?;
            if change.change != Change::Unchanged {
                filed.push(change);
            }
        }
    }
    reconcile_owners(&mut tx, &owners, &evidence, &switched_off, &fleet, now)?;
    tx.commit()?;
    let mut reported = BTreeSet::new();
    filed.retain(|change| reported.insert(change.ticket.clone()));
    Ok(filed)
}

fn reconcile_owners(
    tx: &mut Transaction<'_>,
    owners: &[(TicketId, Repair)],
    evidence: &[Evidence],
    switched_off: &BTreeSet<CheckName>,
    fleet: &Fleet,
    now: Timestamp,
) -> Result<()> {
    for (owner, repair) in owners {
        if repair.evidence.is_empty() {
            continue;
        }
        match clearance(repair, evidence, switched_off) {
            Clearance::Passed => {
                close(
                    tx,
                    owner,
                    "The current train head has the required verdicts.",
                    now,
                )?;
            }
            Clearance::SwitchedOff => {
                if !super::train_unattributed::settle_switched(
                    tx,
                    owner,
                    repair,
                    switched_off,
                    now,
                )? && let Some(ticket) = tickets::load(tx, owner.as_str())?
                {
                    train_silent::requeue_abandoned(tx, &ticket, fleet, now)?;
                }
            }
            Clearance::Active => {
                if let Some(ticket) = tickets::load(tx, owner.as_str())? {
                    train_silent::requeue_abandoned(tx, &ticket, fleet, now)?;
                }
            }
        }
    }
    Ok(())
}

/// Cloud Git credentials cannot push a private train ref.
pub(super) const NEEDS_FLEET: &str = "needs:fleet";

/// How many of one family's checks without a verdict a repair ticket names. A cause such as a
/// harness that does not compile leaves every check of the family without one (12,527 on
/// December 16), and their names add nothing past the first few. The repair clears once these
/// pass, and any of the family's checks still without a verdict are filed again.
const NO_VERDICT_PER_FAMILY: usize = 3;

/// The first [`NO_VERDICT_PER_FAMILY`] checks of each family that `snapshot` gave up on and
/// still requires without a verdict.
fn no_verdict_sample(snapshot: &Evidence) -> Vec<&ResultKey> {
    let required: HashSet<_> = snapshot.required.iter().collect();
    let answered: HashSet<_> = snapshot.passed.iter().chain(&snapshot.failed).collect();
    let mut per_family: BTreeMap<&str, usize> = BTreeMap::new();
    snapshot
        .incomplete
        .iter()
        .filter(|key| required.contains(key) && !answered.contains(key))
        .filter(|key| {
            let count = per_family.entry(key.check.family()).or_default();
            *count += 1;
            *count <= NO_VERDICT_PER_FAMILY
        })
        .collect()
}

fn reject(message: &str) -> StoreError {
    StoreError::Rejected(message.into())
}

fn repairable(train: &Record) -> bool {
    matches!(train.phase, Phase::Verifying | Phase::Repairing)
}

pub(super) fn same_check(a: &ResultKey, b: &ResultKey) -> bool {
    a.check == b.check && a.platform == b.platform
}

/// Whether `evidence` shows that `result`, seen failing on `platform`, now passes. A
/// `<family>:listing` name stands for a family that could not be listed and is never recorded
/// as a pass: it passes once the platform's listing completes without naming it.
pub(super) fn passed(platform: Os, result: &ResultKey, evidence: &[Evidence]) -> bool {
    if result.check.as_str().ends_with(":listing") {
        return evidence.iter().any(|e| {
            e.platform == platform
                && e.listing_complete
                && !e.failed_listings.contains(&result.check)
                && !e.listing_failures.contains_key(&result.check)
        });
    }
    let has = |keys: &[ResultKey]| keys.iter().any(|key| same_check(key, result));
    !evidence.iter().any(|e| has(&e.failed)) && evidence.iter().any(|e| has(&e.passed))
}

/// Whether a repair ticket's evidence still holds the train, passed on the current head, or
/// only cleared because one or more of its checks were switched off for the train.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Clearance {
    Active,
    Passed,
    SwitchedOff,
}

pub(super) fn clearance(
    repair: &Repair,
    evidence: &[Evidence],
    switched_off: &BTreeSet<CheckName>,
) -> Clearance {
    if let Cause::Infrastructure(platform) = repair.cause {
        return if evidence
            .iter()
            .any(|e| e.platform == platform && complete(e))
        {
            Clearance::Passed
        } else {
            Clearance::Active
        };
    }
    if repair.evidence.is_empty() {
        return Clearance::Active;
    }
    let mut used_switch_off = false;
    for sighting in &repair.evidence {
        let Some(result) = sighting.result.as_ref() else {
            return Clearance::Active;
        };
        if passed(sighting.platform, result, evidence) {
            continue;
        }
        if switched_off.contains(&result.check) {
            used_switch_off = true;
            continue;
        }
        return Clearance::Active;
    }
    if used_switch_off {
        Clearance::SwitchedOff
    } else {
        Clearance::Passed
    }
}

fn owner_index(
    tx: &Transaction<'_>,
    train: &Record,
    owners: &[(TicketId, Repair)],
    cause: &Cause,
    sighting: &Sighting,
    matches_check: impl Fn(&Sighting) -> bool + Copy,
) -> Result<Option<usize>> {
    let index = owners.iter().position(|(_, repair)| repair.cause == *cause);
    match (cause, index) {
        (Cause::Unattributed, _) => {
            // Reuse the owner when only one landing was attributed for this check.
            // A new input hash still needs attribution before it can justify a revert.
            let mut matching = owners.iter().enumerate().filter(|(_, (_, repair))| {
                matches!(repair.cause, Cause::Landing(_))
                    && repair.evidence.iter().any(matches_check)
            });
            let previous = matching.next().map(|(i, _)| i);
            if let Some(i) = previous.filter(|_| matching.next().is_none()).or_else(|| {
                owners.iter().position(|(_, repair)| {
                    matches!(repair.cause, Cause::Landing(_))
                        && repair.evidence.iter().any(|seen| {
                            seen.pin == sighting.pin
                                && seen.result == sighting.result
                                && seen
                                    .attribution
                                    .as_ref()
                                    .is_some_and(|report| report.caused_by.is_some())
                        })
                })
            }) {
                return Ok(Some(i));
            }
            train_provisional::owner_index(tx, train, owners, sighting, matches_check)
        }
        // The hub accepts one repair for each generation, so the failure joins the train's one
        // ticket. On release train 35 each of eight culprits had its own ticket, and six repairs
        // landed one at a time, each with a generation of its own.
        (Cause::Landing(_), None) if settled::hold(tx, train)?.is_some() => {
            train_provisional::owner_index(tx, train, owners, sighting, matches_check)
        }
        (Cause::Landing(_), None) => Ok(owners.iter().position(|(_, repair)| {
            repair.cause == Cause::Unattributed
                && !repair.evidence.is_empty()
                && repair.evidence.iter().all(matches_check)
        })),
        _ => Ok(index),
    }
}

fn new_repair(cause: Cause) -> Repair {
    Repair {
        cause,
        landing: None,
        original_authors: BTreeMap::new(),
        evidence: Vec::new(),
        staging_since: None,
    }
}

fn assign(
    tx: &mut Transaction<'_>,
    train: &Record,
    owners: &mut Vec<(TicketId, Repair)>,
    sighting: Sighting,
    group: Option<&LandingGroup>,
    now: Timestamp,
) -> Result<Filed> {
    let cause = match (group, &sighting.result) {
        (Some(group), _) => Cause::Landing(group.receipt.clone()),
        (None, Some(_)) => Cause::Unattributed,
        (None, None) => Cause::Infrastructure(sighting.platform),
    };
    let matches_check = |seen: &Sighting| {
        seen.result
            .as_ref()
            .zip(sighting.result.as_ref())
            .is_some_and(|(old, incoming)| same_check(old, incoming))
    };
    let index = owner_index(tx, train, owners, &cause, &sighting, matches_check)?;
    let shared = group.is_some()
        && settled::hold(tx, train)?.is_some()
        && index.is_none_or(|i| owners[i].1.cause == Cause::Unattributed);
    let mut repair = index.map_or_else(
        || new_repair(if shared { Cause::Unattributed } else { cause }),
        |index| owners[index].1.clone(),
    );
    let mut rest = Vec::new();
    if let Some(group) = group.filter(|_| shared) {
        repair.original_authors.extend(original_authors(tx, group)?);
    } else if let Some(group) = group {
        repair.cause = Cause::Landing(group.receipt.clone());
        repair.landing = Some(group.clone());
        if repair.original_authors.is_empty() {
            repair.original_authors = original_authors(tx, group)?;
        }
        for (i, (_, existing)) in owners.iter().enumerate() {
            if existing.cause != Cause::Unattributed || Some(i) == index {
                continue;
            }
            let mut unassigned = existing.clone();
            let (joined, remaining): (Vec<_>, Vec<_>) =
                unassigned.evidence.into_iter().partition(matches_check);
            if !joined.is_empty() {
                for seen in joined {
                    if !repair.evidence.contains(&seen) {
                        repair.evidence.push(seen);
                    }
                }
                unassigned.evidence = remaining;
                rest.push((i, unassigned));
            }
        }
    }
    let duplicate = record_sighting(&mut repair, sighting);

    let ticket = index.and_then(|index| owners.get(index)).map(|(id, _)| id);
    let loaded = ticket
        .map(|id| tickets::load(tx, id.as_str()))
        .transpose()?
        .flatten();
    if duplicate
        && index.is_some_and(|i| owners[i].1 == repair)
        && let Some(ticket) = loaded.as_ref().filter(|t| t.status != Status::Closed)
    {
        return Ok(Filed {
            ticket: ticket.id.to_string(),
            change: Change::Unchanged,
        });
    }
    let (ticket, change) = save_ticket(tx, train, &repair, loaded.as_ref(), now)?;
    if let Some(index) = index {
        owners[index].1 = repair;
    } else {
        owners.push((ticket.clone(), repair));
    }
    for (i, remaining) in rest {
        let (id, repair) = &mut owners[i];
        if remaining.evidence.is_empty() {
            close(
                tx,
                id,
                "A confirmed landing repair owns the remaining check.",
                now,
            )?;
            repairs::save(tx, train.pin.train, id, &remaining)?;
        } else {
            let ticket = tickets::load(tx, id.as_str())?;
            save_ticket(tx, train, &remaining, ticket.as_ref(), now)?;
        }
        *repair = remaining;
    }
    Ok(Filed {
        ticket: ticket.to_string(),
        change,
    })
}

pub(super) fn save_ticket(
    tx: &mut Transaction<'_>,
    train: &Record,
    repair: &Repair,
    ticket: Option<&Ticket>,
    now: Timestamp,
) -> Result<(TicketId, Change)> {
    let mut fields = fields(train, repair, settled::hold(tx, train)?);
    let (ticket, change) = if let Some(ticket) = ticket {
        let id = ticket.id.to_string();
        let closed = ticket.status == Status::Closed;
        let mut ops = Vec::new();
        if closed {
            ops.push(Operation::Reopen { id: id.clone() });
            clear_claim(tx, &id, now)?;
        }
        let set_meta = fields.metadata.take().unwrap_or_default();
        ops.push(Operation::Update {
            id,
            set: Some(TicketFields {
                title: fields.title,
                body: fields.body,
                priority: fields.priority,
                ..TicketFields::default()
            }),
            set_meta,
            unset_meta: Vec::new(),
            add_labels: Vec::new(),
            remove_labels: Vec::new(),
        });
        apply(tx, ops, now)?;
        (
            ticket.id.clone(),
            if closed {
                Change::Reopened
            } else {
                Change::Updated
            },
        )
    } else {
        let id = apply(
            tx,
            vec![Operation::Create {
                fields,
                parent: None,
                deps: Vec::new(),
                request_key: None,
            }],
            now,
        )?;
        (id, Change::Created)
    };
    repairs::save(tx, train.pin.train, &ticket, repair)?;
    Ok((ticket, change))
}

pub(super) fn original_authors(
    conn: &Connection,
    group: &LandingGroup,
) -> Result<BTreeMap<TicketId, String>> {
    let mut authors = BTreeMap::new();
    let commits =
        serde_json::to_string(&group.commits).map_err(|e| StoreError::Invalid(e.to_string()))?;
    let mut query = conn.prepare_cached(
        "SELECT actor FROM history h WHERE ticket=?1
         AND EXISTS(SELECT 1 FROM json_each(h.change,'$.landed[1].commits') landed
                    JOIN json_each(?2) member ON member.value=landed.value)
         ORDER BY seq LIMIT 1",
    )?;
    for (ticket, _) in &group.tickets {
        if let Some(actor) = query
            .query_row([ticket.as_str(), &commits], |r| r.get(0))
            .optional()?
        {
            authors.insert(ticket.clone(), actor);
        }
    }
    Ok(authors)
}

fn fields(train: &Record, repair: &Repair, hold: Option<settled::Hold>) -> TicketFields {
    let (subject, label, action) = match &repair.cause {
        Cause::Landing(receipt) => (
            format!("landing {receipt}"),
            repairs::LABEL,
            "Repair the confirmed failure on the release train.",
        ),
        Cause::Unattributed if repair.evidence.iter().any(|s| s.culprit().is_some()) => (
            "its failing checks".into(),
            repairs::LABEL,
            "Repair every failure below in one landing on the release train, and confirm the \
             cause of those without a culprit.",
        ),
        Cause::Unattributed => (
            "checks without a confirmed landing".into(),
            repairs::LABEL,
            "Investigate the failing check on the release train and confirm its cause.",
        ),
        Cause::Infrastructure(platform) => (
            format!("{platform} verifier"),
            repairs::INFRASTRUCTURE_LABEL,
            "Restore the verifier so release checks can resume.",
        ),
    };
    let detail = repair
        .evidence
        .last()
        .and_then(|seen| seen.infrastructure.as_deref())
        .unwrap_or("");
    let title = format!(
        "Release train {} needs a repair for {subject}",
        train.pin.train.0
    );
    let names = |no_verdict: bool| {
        repair
            .evidence
            .iter()
            .filter(|seen| seen.no_verdict == no_verdict && seen.listing_output.is_none())
            .filter_map(|seen| seen.result.as_ref().map(|key| key.check.as_str()))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>()
            .join(", ")
    };
    let mut checks = names(false);
    for seen in &repair.evidence {
        if let (Some(key), Some(output)) = (&seen.result, &seen.listing_output) {
            let _ = write!(
                checks,
                "\n\nListing {} failed on {} at {}. The output ended with\n\n{}",
                key.check, seen.platform, seen.pin.head, output
            );
        }
    }
    let unanswered = names(true);
    // A cause on the train is often already fixed on staging, and a staging fix never reaches
    // the train: the tickets for release train 3's incomplete checks were closed that way.
    let unanswered = if unanswered.is_empty() {
        String::new()
    } else {
        format!(
            "\n\nThese checks have no verdict at the train head: the verifier ran them and gave \
             up, because the command reported nothing for them, hung, could not run here, or a \
             build they need failed. Only a few of each family are named. Find the cause in the \
             train's own copy: a fix that is already on staging still has to be applied to the \
             train as this repair.\n\n{unanswered}"
        )
    };
    let landing = if label == repairs::LABEL {
        LANDING_NOTE
    } else {
        ""
    };
    let waiting = hold
        .filter(|_| label == repairs::LABEL)
        .map_or_else(String::new, held_note);
    let body = format!(
        "The release train at {} is blocked by {subject}. {action}\n\n{checks}{detail}{unanswered}{}{}{landing}{waiting}",
        train.pin.head,
        train_culprits::note(repair),
        conflicted_note(train, repair),
    );
    let context = json!({"base": train.expected_master, "repair": repair});
    let mut labels = vec![filing::HUB_LABEL.into(), label.into(), "tier:high".into()];
    if label == repairs::LABEL {
        labels.push(NEEDS_FLEET.into());
    }
    TicketFields {
        title: Some(title),
        body: Some(body),
        priority: Some(0),
        ticket_type: Some(TicketType::Bug),
        labels: Some(labels),
        metadata: Some(BTreeMap::from([("release_train".into(), context)])),
        ..TicketFields::default()
    }
}

/// Names the staging adaptations that fix this repair's checks on `staging` and conflicted when a
/// verifier applied them to the train.
fn conflicted_note(train: &Record, repair: &Repair) -> String {
    let mut note = String::new();
    for owed in &train.owed {
        let OwedState::Conflicted { receipt, files, .. } = &owed.state else {
            continue;
        };
        if repair
            .evidence
            .iter()
            .filter_map(|seen| seen.result.as_ref())
            .any(|key| owed.covers(key))
        {
            let _ = write!(
                note,
                "\n\nRelease train {} already shipped a repair for some of these checks as {}, \
                 and {} landed it on staging as {receipt}. That landing conflicts with this \
                 train in {}. Apply the same change to the train by hand.",
                owed.train.0,
                owed.source,
                owed.ticket,
                files.join(", ")
            );
        }
    }
    note
}

/// Which checks a repair's worker runs by hand, because the train waits for them and then for the
/// landing. The worker of train 32's repair had fixed every check that held the train by 9:18 AM
/// Pacific on December 23, 2026, and then ran every lint, format and source family by hand until
/// 9:41 AM before it began to land.
const LANDING_NOTE: &str = "\n\nBefore you land, run only the checks that hold the train: \
     `ignite test <names>` with the checks named above, without any that a comment here says are \
     switched off. Once they pass, commit and run `ignite land` at once. Its gate runs the \
     builds, lints and formatting on the repaired commit, so do not run those or any other \
     family by hand first.\n\nWhen the product is right and only a test is wrong, first ask \
     whether the test is worth keeping. Delete it if it protects no behavior a player or caller \
     would notice, or redesign it so that the next correct change does not break it. Update the \
     expected value alone only when that value is the behavior the test exists to hold. Say on \
     this ticket which you did and why.";

/// What a repair's worker does while the generation is still verifying. The ticket is filed at
/// the first failure, but the hub accepts the repair only once every verdict is in (see
/// `settled`), which can be most of an hour later. Workers used to save the repair with
/// `--hold-until <deadline>`, which hid it until the deadline even after the generation
/// settled: on release train 15 one saved repair waited 107 minutes past settlement. A
/// `--hold-until train` hold ends when the generation accepts the repair (see
/// `freeze_holds`), with the deadline as its latest end.
fn held_note(hold: settled::Hold) -> String {
    let until = hold.deadline.map_or_else(String::new, |deadline| {
        format!(" or the train passes its deadline at {deadline}")
    });
    format!(
        "\n\nThis ticket is filed at the generation's first failure, while the rest of its checks \
         may still be running: each further failure is added here as it is reported, and a \
         worker who holds the ticket gets a message. The hub accepts the repair only once every \
         check has a verdict{until}, so that one repair fixes every failure. If `ignite land` refuses because the generation is still verifying, run \
         `ignite train show` to see how far verification has come. If it has more than a few \
         minutes left, run `ignite release --hold-until train -m \"<what the fix does>\"`: it \
         saves the work and offers the ticket again as soon as the generation accepts the \
         repair, when the train moves to another generation or finishes, or at the deadline. \
         Never hold it until the deadline itself, which keeps the repair waiting after the \
         generation settles."
    )
}

pub(super) fn apply(
    tx: &mut Transaction<'_>,
    ops: Vec<Operation>,
    now: Timestamp,
) -> Result<TicketId> {
    let request = BatchRequest {
        preconditions: Vec::new(),
        ops,
    };
    match batch::apply_automatic_in(tx, &request, UPKEEP.actor, UPKEEP.machine, now)? {
        BatchOutcome::Applied(reply) => Ok(reply.results[0].id.clone()),
        BatchOutcome::Conflict(_) => Err(reject("the release repair ticket changed")),
    }
}

pub(super) fn close(
    tx: &mut Transaction<'_>,
    id: &TicketId,
    reason: &str,
    now: Timestamp,
) -> Result<()> {
    if tickets::load(tx, id.as_str())?.is_some_and(|t| t.status != Status::Closed) {
        fleet::release_reservation(tx, id.as_str())?;
        apply(
            tx,
            vec![Operation::Close {
                id: id.to_string(),
                reason: reason.into(),
                include_ready: false,
            }],
            now,
        )?;
    }
    Ok(())
}

fn clear_claim(tx: &Transaction<'_>, id: &str, now: Timestamp) -> Result<()> {
    let columns = ["session", "tree", "machine", "claimed_at", "provider"]
        .map(|column| (column, Value::Null));
    set_columns(tx, id, UPKEEP.actor, &columns, now)
}

#[cfg(test)]
#[path = "train_repair_tests.rs"]
pub(in crate::upkeep) mod tests;

#[cfg(test)]
#[path = "train_gate_tests.rs"]
mod gate_tests;

#[cfg(test)]
#[path = "train_silent_tests.rs"]
mod silent_tests;

#[cfg(test)]
#[path = "train_settled_tests.rs"]
mod settled_tests;
