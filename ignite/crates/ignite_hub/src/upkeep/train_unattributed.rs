//! Settles a train failure that no landing could be attributed to once the repair window ends,
//! and a failure whose repair the hub refused as too wide.
//!
//! A failure attributed to a landing is deferred when the window (`[train] defer_after_minutes`)
//! ends: the landing and its dependents are undone. A failure with no attributed landing has
//! nothing to undo, so before this it held the train until someone repaired it or the train was
//! escalated after six hours. Now the candidate rule (`docs/ignite.md`, "Candidates, budgets and
//! recovery") decides it as soon as the window ends:
//!
//! - A check whose record has no product catch is switched off with the actor `train`, and the
//!   switch is written to the train's journal. A train switches a check off to ship, not because
//!   the check is worthless, so the weekly deletion batch, which collects the `candidate` actor's
//!   switch-offs, does not propose it. Instead the check joins its family's triage ticket at once
//!   ("Triage switched-off <family> checks", `super::triage`), whose worker retires it, rewrites
//!   it or fixes the product, and lands that change, which switches it back on.
//!   Once every failure at the head is switched off, the train starts a new generation on the
//!   same head, whose verifiers list it without those checks, so the train ships without them.
//! - A check with a product catch in its record, or one in `[rules] protected` or a build family,
//!   keeps holding the train. Its failure already has an open repair ticket (the train's
//!   `train-repair` ticket, `super::train_repairs`), so upkeep files nothing new: it comments on
//!   that ticket once, saying that the check stays on and holds the train until the ticket
//!   repairs it or someone switches it off with `ignite flaky off`.
//! - A failing check that is already switched off (by hand with `ignite flaky off`, or by a
//!   candidate) gets a train switch-off record too, and its switch is left as it is. Without the
//!   record, the next generation listed it again and failed it again: on release train 5 a
//!   client test that was already off held a generation until the incident commander switched it
//!   back on so that upkeep could switch it off for the train.
//! - A check this train already switched off stays settled for the whole train, even after a
//!   landing on `staging` switches it back on, because the train does not carry that landing.
//!   Before this, upkeep switched it off again on every pass that still saw the old failure in
//!   the generation's evidence. On release train 8 (December 17) two other checks held
//!   generation 1, so it was never recut, and upkeep switched the same three `pytest` checks off
//!   four times in one hour, filing a new triage ticket each time, after each worker who fixed
//!   them on `staging` switched them back on.
//! - A check that fails again in a later generation after this train switched it off is an
//!   Ignite fault: the verifier listed a check the hub told it to leave out, so every new
//!   generation fails it again. Release train 4 (December 16) recut its head three times this
//!   way, and each generation failed the same 20 switched-off checks, for 2 hours 25 minutes
//!   before anyone looked. Upkeep now escalates the train the first time it happens.
//!
//! Past the train's deadline (`[train] deadline_minutes` from the cut, see the store's
//! `train::deadline`) upkeep does not wait for the repair window: it settles each failure as soon
//! as the generation has one. A check with a product catch still holds the train, and upkeep
//! comments on its repair ticket again, naming the check's catch record and the train's elapsed
//! time.
//!
//! Past the deadline the hub also refuses a repair that would rerun most of the generation, and
//! records the refusal (the store's `train::deadline`). Upkeep then switches the refused checks
//! off by the rules above, whether or not a landing is attributed to them: a protected check, a
//! build check and a check with a product catch still hold the train. An attributed failure whose
//! repair was not refused is left to the train, which undoes its landing. Without this, the
//! refusal told the worker that upkeep would switch the checks off, and upkeep skipped every
//! attributed failure: on December 24 release train 35 stood still until a worker ran
//! `ignite flaky off`.
//!
//! Upkeep used to file a separate justiciar ticket of fault category `release-train-stall` for
//! these held checks ("Release train N is held by checks with no attributed landing", and past
//! the deadline a P0 `incident`, "Release train N is past its deadline, held by ..."). Every
//! such ticket duplicated the open repair ticket that owned the same failures: on train 4 the
//! justiciar on the escalation waited for repair ticket AY46X's fixes, and on train 7 the worker
//! on the incident waited for repair ticket ABA86's, and both closed with nothing landed. The
//! six-hour escalation (`super::master_lag::trains::escalate_train`) still covers a train whose
//! repair ticket is closed or missing, and a check this train switched off that fails again still
//! files its own alarm, because no repair ticket can fix the verifier.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use ignite_core::config::{Os, Rules};
use ignite_core::ids::{CheckName, MachineId, TicketId};
use ignite_core::protocol::hub::{CheckState, ResultKey};
use ignite_core::protocol::tickets::{BatchRequest, Operation, Status};
use ignite_core::shutdown::local_text;
use ignite_core::time::{Timestamp, pacific_offset_minutes};
use ignite_core::tipround::shared::Policy;
use ignite_core::tipround::shared::train::{Evidence, Phase, Record, Settings};
use ignite_store::hub::batch::{self, BatchOutcome};
use ignite_store::hub::check_state::{self, Switch};
use ignite_store::hub::train::deadline;
use ignite_store::hub::train::repairs::{Cause, Repair};
use ignite_store::hub::train::switch_offs::{self, SwitchOff};
use ignite_store::hub::{candidate_round, tickets, train};
use ignite_store::{Result, StoreError};
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior};

use super::filing::{self, Filed, UPKEEP};
use super::master_lag::trains;
use super::orphaned_off;
use super::train_repairs::{self, Clearance};
use super::triage::{self, Member};
use super::unproven_holds::caught_a_defect;

/// The actor of a train's switch-off. The weekly deletion batch ignores it.
pub(super) const TRAIN_ACTOR: &str = "train";

/// A check switched off in this pass, with the result that failed and its repair ticket.
struct Switched {
    key: ResultKey,
    family: String,
    had_regression: bool,
    owner: TicketId,
    /// Whether the hub refused the failure's repair as too wide.
    refused: bool,
}

/// Switch off or escalate each unattributed or repair-refused failure of the active train whose
/// repair window has ended, or that has failed past the train's deadline, start a new generation once no failure
/// at the head is still switched on, tell the repair tickets of the checks that keep holding the
/// train, and return the escalation it filed for relisted checks, if any.
pub(super) fn settle(conn: &mut Connection, rules: &Rules, now: Timestamp) -> Result<Vec<Filed>> {
    let Some(settings) = candidate_round::policy(conn)?
        .and_then(|policy| policy.train)
        .filter(|settings| settings.switch_off_unattributed)
    else {
        return Ok(Vec::new());
    };
    if !train::status(conn)?
        .active
        .is_some_and(|record| due(&settings, &record, now))
    {
        return Ok(Vec::new());
    }
    let mut tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let Some(record) = train::status(&tx)?
        .active
        .filter(|record| due(&settings, record, now))
    else {
        return Ok(Vec::new());
    };
    let owners = train::repairs::owners(&tx, record.pin.train)?;
    let evidence = train::evidence(&tx, &record.pin)?;
    let policy = candidate_round::policy(&tx)?;
    let relisted = relisted(&tx, &record)?;
    let refused = deadline::refused(&tx, &record.pin)?;
    let mut recorded: BTreeSet<CheckName> = switch_offs::checks(&tx, record.pin.train)?
        .into_iter()
        .collect();
    let mut held: BTreeMap<TicketId, BTreeSet<String>> = BTreeMap::new();
    let mut already_off_owners: BTreeSet<TicketId> = BTreeSet::new();
    let mut failing = false;
    let mut still_on = false;
    let mut switched = Vec::new();
    for snapshot in &evidence {
        for key in &snapshot.failed {
            failing = true;
            // Already switched off for this train. Its verifiers leave it out whatever its switch
            // now says, so a landing that switched it back on leaves it settled here too.
            if recorded.contains(&key.check) {
                continue;
            }
            let check = key.check.as_str();
            let state = check_state::state(&tx, check)?;
            if state == Some(CheckState::Off) {
                recorded.insert(key.check.clone());
                if let Some(owner) = already_off(&tx, &owners, &record, key, now)? {
                    already_off_owners.insert(owner);
                }
                continue;
            }
            // An earlier train's repair fixed this check, and this train must carry that repair.
            if record.owes_check(key) {
                still_on = true;
                continue;
            }
            let unattributed = unattributed_owner(&tx, &owners, key)?;
            let refusal = refused.get(&key.check);
            let Some(owner) = refusal.or(unattributed.as_ref()).cloned() else {
                still_on = true;
                continue;
            };
            if state != Some(CheckState::On)
                || keeps_holding(rules, policy.as_ref(), check)
                || caught_a_defect(&tx, rules, check)?
            {
                still_on = true;
                // An attributed failure is the train's to defer, so only the repair ticket of
                // an unattributed one is told that it holds the train.
                if unattributed.is_some() {
                    held.entry(owner).or_default().insert(check.to_owned());
                }
                continue;
            }
            switched.push(switch_off(
                &tx,
                &record,
                key,
                owner,
                refusal.is_some(),
                now,
            )?);
            recorded.insert(key.check.clone());
        }
    }
    hold(
        &mut tx,
        &record,
        &owners,
        &evidence,
        &recorded,
        already_off_owners,
        switched,
        now,
    )?;
    if failing && !still_on {
        recut_settled(&tx, &settings, &record, now)?;
    }
    let stage = Stage::of(&settings, &record, now);
    for (owner, checks) in &held {
        tell_owner(&mut tx, &record, owner, checks, stage, now)?;
    }
    tx.commit()?;
    relisted_alarm(conn, &record, &relisted, now)
}

/// Starts a new generation once every failure at the head is switched off.
fn recut_settled(
    tx: &Transaction<'_>,
    settings: &Settings,
    record: &Record,
    now: Timestamp,
) -> Result<()> {
    // Past the deadline a platform still verifying would only add verdicts to a generation that
    // cannot ship, so the new generation starts without waiting for it to finish.
    if (record.phase == Phase::Repairing || settings.past_deadline(record, now))
        && train::unfinished(tx, record.pin.train)?.is_none()
    {
        switch_offs::recut(
            tx,
            &record.pin,
            &upkeep_machine()?,
            "Every failure at the head was switched off for the train.",
            now,
        )?;
    }
    Ok(())
}

/// The ticket metadata key on a repair ticket that maps each check upkeep has told it holds the
/// train to the [`Stage`] it was told at, so that each check is reported once per stage.
pub(super) const HELD_KEY: &str = "train_held_checks";

/// When upkeep found a check holding the train.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Stage {
    /// At the end of the repair window, before the deadline.
    Window,
    /// Past the train's deadline.
    Deadline,
}

impl Stage {
    fn of(settings: &Settings, record: &Record, now: Timestamp) -> Self {
        if settings.past_deadline(record, now) {
            Stage::Deadline
        } else {
            Stage::Window
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Stage::Window => "window",
            Stage::Deadline => "deadline",
        }
    }

    fn parse(text: &str) -> Option<Self> {
        match text {
            "window" => Some(Stage::Window),
            "deadline" => Some(Stage::Deadline),
            _ => None,
        }
    }
}

/// Comment on `owner`, the open repair ticket of `checks`, that each of them stays on and holds
/// the train, unless it already said so at `stage` or a later one.
fn tell_owner(
    tx: &mut Transaction<'_>,
    record: &Record,
    owner: &TicketId,
    checks: &BTreeSet<String>,
    stage: Stage,
    now: Timestamp,
) -> Result<()> {
    let Some(ticket) = tickets::load(tx, owner.as_str())? else {
        return Ok(());
    };
    let mut told: serde_json::Map<String, serde_json::Value> = ticket
        .metadata
        .get(HELD_KEY)
        .and_then(serde_json::Value::as_object)
        .cloned()
        .unwrap_or_default();
    let new: BTreeSet<&String> = checks
        .iter()
        .filter(|check| {
            told.get(check.as_str())
                .and_then(serde_json::Value::as_str)
                .and_then(Stage::parse)
                .is_none_or(|earlier| earlier < stage)
        })
        .collect();
    if new.is_empty() {
        return Ok(());
    }
    let id = record.pin.train.0;
    let head = &record.pin.head;
    let text = match stage {
        Stage::Window => {
            let ended = record.defer_at.unwrap_or(now);
            let ended = local_text(ended, pacific_offset_minutes(ended));
            let names = new.iter().map(|c| format!("`{c}`")).collect::<Vec<_>>();
            format!(
                "The repair window of release train {id} ended at {ended} Pacific, and no landing                  could be attributed to the failure of {} at head {head}. Each of these checks is                  protected, is a build check or has caught a product defect before, so upkeep                  left it on, and it holds the train until this ticket repairs it. If a check is                  wrong instead, switch it off with `ignite flaky off`, which takes it out of the                  train's next generation.",
                names.join(", ")
            )
        }
        Stage::Deadline => {
            let elapsed = now.seconds_since(record.started_at).max(0.0) / 60.0;
            let (hours, minutes) = (elapsed as u64 / 60, elapsed as u64 % 60);
            let mut list = String::new();
            for check in &new {
                let catches = deadline::product_catches(tx, check)?;
                let why = if catches.is_empty() {
                    "no product catch on record; it is protected or a build check".to_owned()
                } else {
                    format!(
                        "fixes that changed product behavior: {}",
                        catches.join(", ")
                    )
                };
                let _ = write!(list, "\n- `{check}`: {why}.");
            }
            format!(
                "Release train {id} was cut {hours} h {minutes} min ago and is past its deadline.                  Its head {head} fails these checks, and upkeep left each one on, because a                  failure of it has caught a product defect before or it is protected, so it                  holds the train until this ticket repairs it:{list}\n\nIf a check is wrong                  instead, switch it off with `ignite flaky off`, which takes it out of the                  train's next generation."
            )
        }
    };
    for check in new {
        told.insert(check.clone(), stage.as_str().into());
    }
    let request = BatchRequest {
        preconditions: Vec::new(),
        ops: vec![
            Operation::Comment {
                id: owner.to_string(),
                text,
            },
            Operation::Update {
                id: owner.to_string(),
                set: None,
                add_labels: Vec::new(),
                remove_labels: Vec::new(),
                set_meta: [(HELD_KEY.to_owned(), serde_json::Value::Object(told))].into(),
                unset_meta: Vec::new(),
            },
        ],
    };
    match batch::apply_in(tx, &request, UPKEEP.actor, UPKEEP.machine, now)? {
        BatchOutcome::Applied(_) => Ok(()),
        BatchOutcome::Conflict(_) => Err(StoreError::Rejected(format!(
            "telling {owner} that its checks hold the train conflicted"
        ))),
    }
}

/// The checks failed at the current generation that this train switched off in an earlier one.
fn relisted(conn: &Connection, record: &Record) -> Result<BTreeSet<String>> {
    let earlier: BTreeSet<String> = switch_offs::entries(conn, record.pin.train)?
        .into_iter()
        .filter(|entry| entry.pin.generation < record.pin.generation)
        .map(|entry| entry.check.to_string())
        .collect();
    let mut relisted = BTreeSet::new();
    for snapshot in train::failures(conn, &record.pin)? {
        relisted.extend(
            snapshot
                .failed
                .iter()
                .map(|key| key.check.to_string())
                .filter(|check| earlier.contains(check)),
        );
    }
    Ok(relisted)
}

/// Switches `key`'s check off for `record`'s train, journals it, and returns what [`hold`]
/// needs to attach it to a restore ticket.
fn switch_off(
    tx: &Transaction<'_>,
    record: &Record,
    key: &ResultKey,
    owner: TicketId,
    refused: bool,
    now: Timestamp,
) -> Result<Switched> {
    let check = key.check.as_str();
    let cause = cause(record.pin.train.0, refused);
    let reason = format!(
        "T{}, and no fix of this check has changed product behavior, so upkeep switched it \
         off and the train verifies again without it.",
        &cause[1..]
    );
    check_state::switch(
        tx,
        &Switch {
            check,
            state: CheckState::Off,
            actor: TRAIN_ACTOR,
            machine: UPKEEP.machine,
            note: &reason,
            ticket: Some(owner.as_str()),
            at: now,
        },
    )?;
    switch_offs::record(
        tx,
        &SwitchOff {
            check: key.check.clone(),
            result: key.clone(),
            pin: record.pin.clone(),
            ticket: Some(owner.clone()),
            reason,
            at: now,
        },
    )?;
    Ok(Switched {
        key: key.clone(),
        family: family_of(tx, check)?,
        had_regression: orphaned_off::has_regression(tx, check)?,
        owner,
        refused,
    })
}

/// Why upkeep may switch a failing check off for train `id`, as a clause of a sentence.
fn cause(id: u64, refused: bool) -> String {
    if refused {
        format!(
            "the hub refused the repair of this failure as too wide for release train {id}, \
             which is past its deadline"
        )
    } else {
        format!(
            "the repair window of release train {id} ended with no landing attributed to this \
             failure"
        )
    }
}

/// Records a train switch-off for `key`, whose check is already switched off, and leaves its
/// switch as it is. The repair ticket that owns the failure, if any, owns the record.
fn already_off(
    tx: &Transaction<'_>,
    owners: &[(TicketId, Repair)],
    record: &Record,
    key: &ResultKey,
    now: Timestamp,
) -> Result<Option<TicketId>> {
    let owner = owners
        .iter()
        .find(|(_, repair)| {
            repair.evidence.iter().any(|seen| {
                seen.result
                    .as_ref()
                    .is_some_and(|r| r.check == key.check && r.platform == key.platform)
            })
        })
        .map(|(id, _)| id.clone());
    switch_offs::record(
        tx,
        &SwitchOff {
            check: key.check.clone(),
            result: key.clone(),
            pin: record.pin.clone(),
            ticket: owner.clone(),
            reason: format!(
                "{} failed on release train {} while already switched off, so the train \
                 verifies again without it.",
                key.check, record.pin.train.0
            ),
            at: now,
        },
    )?;
    Ok(owner)
}

/// Put the checks switched off in this pass on their families' triage tickets, tell each repair
/// ticket why its check is off and which ticket now holds it, and transactionally settle each
/// affected repair owner so a newly switched check has one dispatchable owner immediately.
#[allow(clippy::too_many_arguments)]
fn hold(
    tx: &mut Transaction<'_>,
    record: &Record,
    owners: &[(TicketId, Repair)],
    evidence: &[Evidence],
    recorded: &BTreeSet<CheckName>,
    already_off_owners: BTreeSet<TicketId>,
    switched: Vec<Switched>,
    now: Timestamp,
) -> Result<()> {
    let train = record.pin.train.0;
    let head = record.pin.head.to_string();
    let mut groups: BTreeMap<String, Vec<Switched>> = BTreeMap::new();
    for item in switched {
        groups.entry(item.family.clone()).or_default().push(item);
    }
    let mut owner_triage: BTreeMap<TicketId, BTreeSet<String>> = BTreeMap::new();
    for (family, group) in groups {
        let mut members = Vec::new();
        for item in &group {
            let key = &item.key;
            let on = key.platform.map_or("any platform", Os::as_str);
            let mut line = format!(
                "failed on {on} with input hash `{}` (repair ticket {}).",
                key.hash, item.owner
            );
            if let Some(ticket) = tickets::load(tx, item.owner.as_str())? {
                let notes = ticket.notes.trim();
                if !notes.is_empty() {
                    let _ = write!(line, " The diagnosis recorded there: {notes}");
                }
                let work = triage::owner_work_note(&ticket);
                if !work.is_empty() {
                    let _ = write!(line, " {work}");
                }
            }
            members.push(Member {
                name: key.check.to_string(),
                had_regression: item.had_regression,
                line,
            });
        }
        let because = if group.iter().any(|item| item.refused) {
            format!(
                "the hub refused a repair of their failure at head {head} as too wide for a \
                 train past its deadline, or no landing was attributed to it,"
            )
        } else {
            format!(
                "its repair window ended with no landing attributed to their failure at head \
                 {head}"
            )
        };
        let why = format!(
            "Release train {train} switched these checks in `{family}` off to ship, because \
             {because} and no fix of them has ever changed product behavior. Switching a check \
             off for a train does not mean it is worthless: repair it or retire it."
        );
        triage::hold(tx, &family, &members, &head, &why, now)?;
        for item in &group {
            let restore = triage::holder(tx, item.key.check.as_str())?.unwrap_or_default();
            let reason = format!(
                "{}: {}, and no fix of this check has changed product behavior, so upkeep \
                 switched it off and the train verifies again without it. Ticket {restore} \
                 holds it until it is repaired or retired.",
                item.key.check,
                cause(record.pin.train.0, item.refused)
            );
            comment(tx, &item.owner, &reason, now)?;
            if !restore.is_empty() {
                owner_triage
                    .entry(item.owner.clone())
                    .or_default()
                    .insert(restore);
            }
        }
    }
    let affected: BTreeSet<TicketId> = owner_triage
        .keys()
        .cloned()
        .chain(already_off_owners)
        .collect();
    for owner in affected {
        let Some((_, repair)) = owners.iter().find(|(id, _)| id == &owner) else {
            continue;
        };
        let Some(ticket) = tickets::load(tx, owner.as_str())? else {
            continue;
        };
        if ticket.status == Status::Closed {
            continue;
        }
        if ticket.status == Status::InProgress {
            if let Some(triage_ids) = owner_triage.get(&owner) {
                for triage_id in triage_ids {
                    triage::defer_for_owner(tx, triage_id, &ticket, now)?;
                }
            }
            continue;
        }
        if train_repairs::clearance(repair, evidence, recorded) == Clearance::SwitchedOff {
            settle_switched(tx, &owner, repair, recorded, now)?;
        }
    }
    Ok(())
}

/// Close an unclaimed repair whose remaining checks were switched off for the train once every
/// switched-off check has a verified restoration owner, and release any triage ticket waiting on
/// it. Preserves active claims and any saved branch metadata on the repair ticket.
pub(super) fn settle_switched(
    tx: &mut Transaction<'_>,
    owner: &TicketId,
    repair: &Repair,
    switched_off: &BTreeSet<CheckName>,
    now: Timestamp,
) -> Result<bool> {
    let mut holders = BTreeSet::new();
    for sighting in &repair.evidence {
        let Some(result) = sighting.result.as_ref() else {
            return Ok(false);
        };
        if !switched_off.contains(&result.check) {
            continue;
        }
        let check = result.check.as_str();
        if !triage::handoff_verified(tx, check)? {
            return Ok(false);
        }
        if let Some(holder) = triage::holder(tx, check)? {
            holders.insert(holder);
        }
    }
    let Some(ticket) = tickets::load(tx, owner.as_str())? else {
        return Ok(false);
    };
    if ticket.status == Status::Closed || ticket.status == Status::InProgress {
        return Ok(false);
    }
    let reason = if holders.is_empty() {
        "Every remaining failing check on this repair was switched off for the release train."
            .to_owned()
    } else {
        format!(
            "Every remaining failing check on this repair was switched off for the release train \
             and handed to triage ({}).",
            holders.into_iter().collect::<Vec<_>>().join(", ")
        )
    };
    train_repairs::close(tx, owner, &reason, now)?;
    triage::release_owner_holds(tx, &ticket, now)?;
    Ok(true)
}

/// The family `check` is listed in, or its name's prefix when it is not listed.
fn family_of(conn: &Connection, check: &str) -> Result<String> {
    let listed: Option<String> = conn
        .query_row(
            "SELECT family FROM checks WHERE name = ?1",
            [check],
            |row| row.get(0),
        )
        .optional()?;
    Ok(listed.unwrap_or_else(|| check.split(':').next().unwrap_or_default().to_owned()))
}

/// Whether the train's failures are settled now: its repair window has ended, or it is past its
/// deadline and has a failure.
fn due(settings: &Settings, record: &Record, now: Timestamp) -> bool {
    matches!(record.phase, Phase::Verifying | Phase::Repairing)
        && record.broken_build.is_none()
        && (record.defer_at.is_some_and(|at| now >= at)
            || (record.first_failure_at.is_some() && settings.past_deadline(record, now)))
}

/// The open repair ticket that owns `key` as a failure without a confirmed landing, unless a
/// landing has since been attributed to it, which the train defers instead.
fn unattributed_owner(
    conn: &Connection,
    owners: &[(TicketId, Repair)],
    key: &ResultKey,
) -> Result<Option<TicketId>> {
    let sees = |repair: &Repair| {
        repair.evidence.iter().any(|seen| {
            seen.result
                .as_ref()
                .is_some_and(|r| r.check == key.check && r.platform == key.platform)
        })
    };
    let blamed = |repair: &Repair| {
        repair.evidence.iter().any(|seen| {
            seen.culprit().is_some()
                && seen
                    .result
                    .as_ref()
                    .is_some_and(|r| r.check == key.check && r.platform == key.platform)
        })
    };
    if owners.iter().any(|(_, repair)| {
        blamed(repair) || (matches!(repair.cause, Cause::Landing(_)) && sees(repair))
    }) {
        return Ok(None);
    }
    for (id, repair) in owners {
        if repair.cause == Cause::Unattributed
            && sees(repair)
            && tickets::load(conn, id.as_str())?.is_some_and(|t| t.status != Status::Closed)
        {
            return Ok(Some(id.clone()));
        }
    }
    Ok(None)
}

/// Whether `check` is protected by the rules or the published policy, or is a build check, which
/// a train reverts at once instead of waiting out the window.
fn keeps_holding(rules: &Rules, policy: Option<&Policy>, check: &str) -> bool {
    let family = check.split(':').next().unwrap_or_default();
    rules.is_protected(check)
        || policy.is_some_and(|policy| {
            policy.builds.contains(family)
                || policy
                    .protected
                    .as_ref()
                    .is_some_and(|names| names.contains(family) || names.contains(check))
        })
}

fn upkeep_machine() -> Result<MachineId> {
    MachineId::new(UPKEEP.machine)
        .map_err(|error| StoreError::Invalid(format!("upkeep's machine name: {error}")))
}

fn comment(tx: &mut Transaction<'_>, ticket: &TicketId, text: &str, now: Timestamp) -> Result<()> {
    let request = BatchRequest {
        preconditions: Vec::new(),
        ops: vec![Operation::Comment {
            id: ticket.to_string(),
            text: text.to_owned(),
        }],
    };
    match batch::apply_in(tx, &request, UPKEEP.actor, UPKEEP.machine, now)? {
        BatchOutcome::Applied(_) => Ok(()),
        BatchOutcome::Conflict(_) => Err(StoreError::Rejected(format!(
            "commenting on {ticket} conflicted"
        ))),
    }
}

/// File the train's escalation for checks that failed at the current generation although the
/// train switched them off in an earlier one. A new generation cannot help, because the
/// verifier will list them again, so this is an Ignite fault for the justiciar to fix.
fn relisted_alarm(
    conn: &mut Connection,
    record: &Record,
    relisted: &BTreeSet<String>,
    now: Timestamp,
) -> Result<Vec<Filed>> {
    if relisted.is_empty() {
        return Ok(Vec::new());
    }
    let id = record.pin.train;
    let generation = record.pin.generation;
    let checks = relisted.iter().cloned().collect::<Vec<_>>().join(", ");
    let filing = trains::alert(
        id,
        format!(
            "{}\nrelisted at generation {generation}\n{checks}",
            record.started_at
        ),
        format!(
            "Release train {} failed checks it had already switched off",
            id.0
        ),
        format!(
            "Release train {} switched off {checks} in an earlier generation, and generation \
             {generation} at head {} listed and failed them again. The hub sends a train's \
             switch-offs with each verification lease, and the verifier must leave those checks \
             out of its listing. Since that did not happen, every new generation will fail them \
             again, so this is a fault in Ignite, not in the checks. Find why the verifier \
             listed them (its tip-round log, and the `switched_off` field of the hub's train \
             claim response), fix it, deploy the fix, and then start a new generation with \
             `ignite train recut`.",
            id.0, record.pin.head,
        ),
    );
    Ok(filing::file_if(conn, UPKEEP, &filing, now, |tx| {
        Ok(train::status(tx)?
            .active
            .is_some_and(|live| live.pin.train == id))
    })?
    .into_iter()
    .collect())
}

#[cfg(test)]
#[path = "train_unattributed_tests.rs"]
mod tests;
