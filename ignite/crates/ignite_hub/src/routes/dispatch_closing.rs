//! Ticket changes shared by landing and closing.

use std::collections::BTreeMap;

use ignite_core::protocol::tickets::{
    CULPRIT_AFFINITY_KEY, LandedWork, Operation, REVERTED_KEY, Status, Ticket, TicketFields,
};

use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use serde_json::json;

use ignite_core::ids::CheckName;
use ignite_core::protocol::hub::{CheckState, Landed, LandedReply, RegressionRestore, ResultKey};
use ignite_core::protocol::reverted::Mark;
use ignite_core::time::Timestamp;
use ignite_store::hub::check_state::{self, Switch};
use ignite_store::hub::fix_outcomes::LandingFix;
use ignite_store::hub::retirements::{self, Retirement};
use ignite_store::hub::{findings, fleet, tips};

use super::{
    Response, SAVED_BRANCH, SAVED_FILES, apply_in, conflict, load, queue, sql_failure,
    store_failure,
};
use crate::upkeep::last_holder;

/// The operations that close `ticket` with `reason` and forget its saved branch, which the
/// closing session deletes from the remote.
pub(crate) fn closing(ticket: &Ticket, reason: &str) -> Vec<Operation> {
    let mut ops = forgetting(ticket, true);
    ops.push(Operation::Close {
        id: ticket.id.as_str().to_owned(),
        reason: reason.to_owned(),
        include_ready: false,
    });
    ops
}

/// The operations that land `work` under a ticket whose stall has not ended
/// (`crate::upkeep::freeze::holds_open` or `crate::upkeep::justiciar::holds_open`): they forget
/// its saved branch as [`closing`] does, but release the ticket and say why instead of closing
/// it, so that the pool offers it again while `master` still does not move.
pub(super) fn held_open(
    ticket: &Ticket,
    work: &LandedWork,
    restored: bool,
    reason: &str,
) -> Vec<Operation> {
    released(
        ticket,
        work,
        restored,
        &format!(
            "This ticket stays open, and was released, because {reason}. Upkeep closes it once \
             `master` catches up; until then the next worker continues from the mitigations \
             recorded here."
        ),
    )
}

/// The operations that land `work` under a regression ticket that still holds checks failing
/// at the landing's base as well (`Landed::still_failing`): the change neither broke nor fixed
/// them. They release the ticket instead of closing it, so that the pool offers it again for
/// those checks, and the fix already landed did not wait for them.
pub(super) fn partly_fixed(
    ticket: &Ticket,
    work: &LandedWork,
    restored: bool,
    failing: &[CheckName],
) -> Vec<Operation> {
    let names: Vec<&str> = failing.iter().map(CheckName::as_str).collect();
    released(
        ticket,
        work,
        restored,
        &format!(
            "This ticket stays open, and was released, because these checks it holds still fail, \
             as they already did before this landing: {}. The next worker fixes them, or moves \
             each to the ticket of its own landing with `ignite ticket regression move`.",
            names.join(", ")
        ),
    )
}

/// The checks of `ticket`'s open regressions that are still switched off once the landing has
/// switched on those its gate passed ([`switch_on_fixed`] runs first). Nothing runs a
/// switched-off check, so if the ticket closed, no later tip could fail the check and reopen it,
/// and the check would stay off with nobody owning it.
///
/// The daemon refuses a landing whose ticket holds such a check before its gate starts, but a
/// check can be added to the ticket while the gate runs. On 2026-12-10 a hanging check was added
/// to a regression ticket and switched off about a minute before that ticket's landing for
/// another check pushed. The ticket closed, and the hang stayed switched off and unowned until a
/// justiciar noticed it an hour later.
pub(crate) fn unproven_off_checks(tx: &Connection, ticket: &str) -> Result<Vec<String>, Response> {
    let mut stmt = tx
        .prepare(
            "SELECT r.check_name FROM regressions r JOIN checks c ON c.name = r.check_name
         WHERE r.ticket = ?1 AND r.state IN (?2, ?3) AND c.state = 'off' ORDER BY r.check_name",
        )
        .map_err(sql_failure)?;
    stmt.query_map(params![ticket, tips::OPEN, tips::REOPENED], |row| {
        row.get(0)
    })
    .map_err(sql_failure)?
    .collect::<rusqlite::Result<Vec<_>>>()
    .map_err(sql_failure)
}

/// Recheck the claim and its checks together. A daemon can have an outdated
/// list or no list at all when a worker sends a close. A ticket that owes the repair of a
/// landing a release train excluded closes only by naming the landing that repaired it
/// (`restoration::close`).
pub(super) fn guard_close(
    tx: &Transaction,
    ticket: &Ticket,
    close: &ignite_core::protocol::hub::Close,
) -> Result<(), Response> {
    super::holds(ticket, &close.session)?;
    if !close.allow_off && !unproven_off_checks(tx, ticket.id.as_str())?.is_empty() {
        return Err(conflict(
            "the ticket still holds switched-off checks. Run ignite land to verify them on staging",
            Some(ticket),
        ));
    }
    ignite_store::hub::train::restoration::close(tx, &ticket.id, close.replaced_by.as_ref())
        .map_err(|e| match e {
            ignite_store::StoreError::Rejected(refusal) => conflict(&refusal, Some(ticket)),
            other => store_failure(&other),
        })
}

/// The operations that land `work` under a regression ticket that still holds switched-off
/// checks the landing's gate did not run ([`unproven_off_checks`]). They release the ticket
/// instead of closing it, so that the pool offers it again for those checks.
fn off_unproven(
    ticket: &Ticket,
    work: &LandedWork,
    restored: bool,
    off: &[String],
) -> Vec<Operation> {
    released(
        ticket,
        work,
        restored,
        &format!(
            "This ticket stays open, and was released, because it holds switched-off checks that \
             this landing's gate did not run, so nothing shows that they pass: {}. A check added \
             to the ticket while the landing was under way is one of these. The next worker \
             fixes them, or moves each to the ticket of its own landing with `ignite ticket \
             regression move`.",
            off.join(", ")
        ),
    )
}

/// The operations that land `work` under a ticket a tip round reverted when the landing does
/// not hold the reverted change again (`Landed::restores_revert`). They release the ticket with
/// its reverted mark kept and a comment naming the revert and the command that applies the work
/// again, instead of closing it with the work still reverted on the tip.
///
/// On 2026-12-11 a tip round reverted a client feature for a failing Android build. The session
/// that took the reopened ticket landed only the one-line fix for that build and closed the
/// ticket, so the feature stayed reverted while every record called it landed, and nobody
/// noticed for five days.
fn unrestored(ticket: &Ticket, work: &LandedWork, mark: &Mark) -> Vec<Operation> {
    released(
        ticket,
        work,
        false,
        &format!(
            "This ticket stays open, and was released, because this landing does not apply \
             the ticket's reverted work again: {revert} still undoes it on the tip. Run `{cmd}` \
             in the tree, keep the fix, and land again. If the work is already back in another \
             form, or is no longer wanted, close the ticket with `ignite close -m \"<reason>\" \
             --abandon-reverted \"<why>\"`.",
            revert = mark.revert,
            cmd = mark.restore_command(),
        ),
    )
}

/// The operations that forget `ticket`'s saved branch, as [`closing`] does, and release it with a
/// comment saying what landed and `why` it stays open. The reverted mark is forgotten only when
/// the landing `restored` the reverted work.
fn released(ticket: &Ticket, work: &LandedWork, restored: bool, why: &str) -> Vec<Operation> {
    let id = ticket.id.as_str().to_owned();
    let mut ops = forgetting(ticket, restored);
    ops.push(Operation::Update {
        id: id.clone(),
        set: Some(TicketFields {
            status: Some(Status::Open),
            assignee: Some(None),
            ..TicketFields::default()
        }),
        add_labels: Vec::new(),
        remove_labels: Vec::new(),
        set_meta: BTreeMap::new(),
        unset_meta: Vec::new(),
    });
    let commits: Vec<String> = work.commits.iter().map(ToString::to_string).collect();
    let commits = commits.join(", ");
    ops.push(Operation::Comment {
        id,
        text: format!("Landed {commits}. {why}"),
    });
    ops
}

/// The operations that forget `ticket`'s saved branch and, when `restored` says the reverted
/// work is back on the tip (or was given up with `ignite close --abandon-reverted`), its
/// reverted mark, if it has them.
fn forgetting(ticket: &Ticket, restored: bool) -> Vec<Operation> {
    let mut ops = Vec::new();
    let reverted = restored && ticket.metadata.contains_key(REVERTED_KEY);
    let stale: Vec<String> = [
        SAVED_BRANCH,
        SAVED_FILES,
        super::releasing::LANDING_RETRY,
        super::landing_move::LANDING_MOVED,
        crate::upkeep::justiciar::DIAGNOSIS_KEY,
    ]
    .into_iter()
    .chain(reverted.then_some(REVERTED_KEY))
    .chain(reverted.then_some(CULPRIT_AFFINITY_KEY))
    .filter(|key| ticket.metadata.contains_key(*key))
    .map(str::to_owned)
    .collect();
    if !stale.is_empty() {
        ops.push(Operation::Update {
            id: ticket.id.as_str().to_owned(),
            set: None,
            add_labels: Vec::new(),
            remove_labels: if reverted {
                crate::upkeep::culprit_affinity::added_label(ticket)
                    .into_iter()
                    .collect()
            } else {
                Vec::new()
            },
            set_meta: BTreeMap::new(),
            unset_meta: stale,
        });
    }
    ops
}

/// The answer to a repeat of a landing the hub already recorded, or `None` for a new landing.
/// A repeat returns the same reservation while it can still be used.
pub(super) fn repeat(
    tx: &Transaction,
    ticket: &Ticket,
    landed: &Landed,
    now: Timestamp,
) -> Result<Option<Response>, Response> {
    let id = landed.ticket.as_str();
    if ticket.status == Status::Closed && ticket.session.as_ref() == Some(&landed.session) {
        if ticket.landed.as_ref() != Some(&super::slices::primary(landed))
            || queue::chain_machine(tx, &landed.machine, now)
                .map_err(|e| store_failure(&e))?
                .is_none()
        {
            return Ok(Some(Response::json(
                200,
                &json!(LandedReply { next: None }),
            )));
        }
        let next = fleet::reservation_for_landing(
            tx,
            landed.machine.as_str(),
            landed.session.as_str(),
            id,
            now,
        )
        .map_err(|e| store_failure(&e))?;
        return Ok(Some(Response::json(200, &json!(LandedReply { next }))));
    }
    // A repeat of a landing that left its ticket open and released (`closing::held_open`,
    // `closing::partly_fixed`): the work is recorded and the ticket no longer has an assignee.
    if ticket.status != Status::Closed
        && ticket.assignee.is_none()
        && ticket.landed.as_ref() == Some(&super::slices::primary(landed))
    {
        return Ok(Some(Response::json(
            200,
            &json!(LandedReply { next: None }),
        )));
    }
    Ok(None)
}

/// Closes the landed ticket, unless it is the ticket of a landings freeze or a master-lag alert
/// whose stall has not ended, or a regression ticket that still holds checks failing at the
/// landing's base or switched-off checks its gate did not run, or a ticket a tip round reverted
/// whose landing does not hold the reverted work again: those stay open and are released
/// (`closing::held_open`, `closing::partly_fixed`, `closing::off_unproven`,
/// `closing::unrestored`).
pub(super) fn settle(
    tx: &mut Transaction,
    landed: &Landed,
    now: Timestamp,
    fix: &LandingFix,
) -> Result<(), Response> {
    let id = landed.ticket.as_str();
    let hold_reason = if crate::upkeep::freeze::holds_open(tx, id).map_err(|e| store_failure(&e))? {
        crate::upkeep::freeze::note_reproduction(tx, landed).map_err(|e| store_failure(&e))?;
        Some("`master` still lacks a landing made before landings froze".to_owned())
    } else {
        crate::upkeep::justiciar::held_open_landing(tx, id)
            .map_err(|e| store_failure(&e))?
            .map(|landing| format!("`master` still lacks landing {landing}"))
    };
    let ticket = load(tx, id)?;
    let unproven = unproven_off_checks(tx, id)?;
    let mark = Mark::of(&ticket.metadata).filter(|_| landed.restores_revert != Some(true));
    let restored = mark.is_none();
    let mut ops = if let Some(reason) = hold_reason {
        held_open(&ticket, &landed.work, restored, &reason)
    } else if !landed.still_failing.is_empty() {
        partly_fixed(&ticket, &landed.work, restored, &landed.still_failing)
    } else if !unproven.is_empty() {
        off_unproven(&ticket, &landed.work, restored, &unproven)
    } else if let Some(mark) = &mark {
        unrestored(&ticket, &landed.work, mark)
    } else {
        if let Some(group) = ticket
            .metadata
            .get(REVERTED_KEY)
            .and_then(|v| v.get("group"))
            && let Some(receipt) = landed.work.commits.last()
        {
            let group: ignite_core::tipround::shared::train::LandingGroup =
                serde_json::from_value(group.clone())
                    .map_err(|e| super::failure(409, &e.to_string()))?;
            ignite_store::hub::train::restoration::landed(
                tx,
                &ticket.id,
                &group.receipt,
                receipt,
                now,
            )
                .map_err(|e| store_failure(&e))?;
        }
        super::close_after_landing(tx, landed, now, fix)?;
        findings::close_ticket(tx, id, now).map_err(|e| store_failure(&e))?;
        return Ok(());
    };
    // The ticket stays open, so the session that landed it continues it when it is offered again.
    let holder = last_holder::holding(tx, &ticket, &landed.session, &landed.machine)
        .map_err(|e| store_failure(&e))?;
    ops.extend(last_holder::update(&ticket, holder.as_ref()));
    apply_in(tx, ops, &landed.session, &landed.machine, now)?;
    Ok(())
}

/// The note on the record of a check that a landing switched on.
pub(super) const SWITCHED_ON: &str = "switched on by the landing that fixed it";

/// The note on the record of a deleted check that a landing explicitly retired.
pub(super) const RETIRED_BY_LANDING: &str = "retired by the landing that deleted it";

/// Retires each check in `landed.retire`, the landing ticket's own regression checks that the
/// landing gate's listing of the candidate left out. Each regression is marked `retired` (never
/// `fixed`) and audited in `check_retirements` and in a ticket comment, so the ticket can close.
///
/// A switched-off check stays off. On 2026-12-12 a landing retired 21 interface checks whose
/// names its gate's listing left out but tip verification's listing of the same commits still
/// had. The hub switched them back on, and two later tips failed on them. The gate's listing
/// cannot settle a deletion by itself, so the first verified tip that contains the landing
/// settles it (see `crate::upkeep::regressions::retiring::confirm_by_tip`): the check is
/// switched on when that tip's listing confirms it absent, and its regression reopens when the
/// listing still names it. Checks held by another ticket are left alone.
pub(super) fn retire_deleted(
    tx: &mut Transaction,
    landed: &Landed,
    now: Timestamp,
) -> Result<(), Response> {
    if landed.retire.is_empty() {
        return Ok(());
    }
    let fail = |e: ignite_store::StoreError| store_failure(&e);
    let open = tips::open_regressions(tx).map_err(fail)?;
    let commit = landed
        .work
        .commits
        .last()
        .map_or("", ignite_core::ids::Commit::as_str);
    let note = if landed.work.note.trim().is_empty() {
        RETIRED_BY_LANDING
    } else {
        landed.work.note.as_str()
    };
    let mut retired = Vec::new();
    let mut kept_off = Vec::new();
    for check in &landed.retire {
        let name = check.as_str();
        let held = open
            .iter()
            .any(|(open_check, ticket)| open_check == name && ticket == landed.ticket.as_str());
        if !held {
            continue;
        }
        tips::regression_retired(tx, name).map_err(fail)?;
        retirements::record(
            tx,
            &Retirement {
                check: name,
                ticket: landed.ticket.as_str(),
                commit,
                actor: landed.session.as_str(),
                machine: landed.machine.as_str(),
                note,
                evidence: retirements::CANDIDATE_LISTING,
                at: now,
            },
        )
        .map_err(fail)?;
        if check_state::state(tx, name).map_err(fail)? == Some(CheckState::Off) {
            kept_off.push(name);
        }
        retired.push(name);
    }
    if !retired.is_empty() {
        let commit_label = if commit.is_empty() {
            "candidate"
        } else {
            commit
        };
        let ops = vec![Operation::Comment {
            id: landed.ticket.as_str().to_owned(),
            text: format!(
                "{} retired deleted regression check(s) at {commit_label}: {}.{}",
                landed.session,
                retired.join(", "),
                if kept_off.is_empty() {
                    String::new()
                } else {
                    format!(
                        " These stay switched off until a verified tip that contains this \
                         landing lists their families: {}. A check that tip's listing still \
                         names was not deleted, and its regression reopens on this ticket.",
                        kept_off.join(", ")
                    )
                }
            ),
        }];
        apply_in(tx, ops, &landed.session, &landed.machine, now)?;
    }
    Ok(())
}

/// Switches on each check in `landed.switch_on`, the checks of the landing ticket's own
/// regressions that the hub had switched off and that passed on the pushed commit: in the
/// landing's gate, or on its replay when the gate ran on an older base. It
/// records the landing's session and machine as who did it, as `ignite flaky on` records its
/// caller. A check that is not off, or whose open regression another ticket holds, is left
/// alone. The worker used to switch such a check on before landing, and every tip round
/// without the fix then failed it again.
pub(super) fn switch_on_fixed(
    tx: &Transaction,
    landed: &Landed,
    now: Timestamp,
) -> Result<(), Response> {
    if landed.switch_on.is_empty() || landed.work.commits.is_empty() {
        return Ok(());
    }
    // A gate before a replay describes the inputs before the replay. Only a pass on the commit
    // actually pushed can put a held check back into service.
    let proofs = if landed.work.gated_base.is_some() {
        &landed.work.replay_passes
    } else {
        &landed.work.repair_passes
    };
    let ticket = load(tx, landed.ticket.as_str())?;
    let families = super::family_platforms(tx).map_err(|e| store_failure(&e))?;
    for check in &landed.switch_on {
        if landed.still_failing.contains(check) {
            continue;
        }
        let Some(key) = proofs.iter().find(|key| key.check == *check) else {
            continue;
        };
        let switch = Switch {
            check: check.as_str(),
            state: CheckState::On,
            actor: landed.session.as_str(),
            machine: landed.machine.as_str(),
            note: SWITCHED_ON,
            ticket: Some(landed.ticket.as_str()),
            at: now,
        };
        switch_proven(tx, &ticket, key, &families, &switch)?;
    }
    Ok(())
}

/// A named pass must belong to the current owner. Portable families use platformless passes.
/// For other families, use the recorded failure platform when available.
fn switch_proven(
    tx: &Transaction,
    ticket: &Ticket,
    key: &ResultKey,
    families: &BTreeMap<String, ignite_core::manifest::Platforms>,
    switch: &Switch<'_>,
) -> Result<bool, Response> {
    let recorded: Option<Option<String>> = tx
        .query_row(
            "SELECT r.platform FROM regressions r JOIN checks c ON c.name = r.check_name
         WHERE r.ticket = ?1 AND r.check_name = ?2 AND r.state IN (?3, ?4) AND c.state = 'off'",
            params![
                ticket.id.as_str(),
                key.check.as_str(),
                tips::OPEN,
                tips::REOPENED
            ],
            |row| row.get(0),
        )
        .optional()
        .map_err(sql_failure)?;
    let Some(recorded) = recorded else {
        return Ok(false);
    };
    let required = recorded
        .as_deref()
        .or_else(|| ticket.needs_os.map(ignite_core::config::Os::as_str));
    let family = families.get(key.check.family());
    let matches = match (family, required) {
        (Some(family), _) if family.is_any() => key.platform.is_none(),
        (_, Some(os)) if !os.is_empty() => key.platform.is_some_and(|p| p.as_str() == os),
        (Some(family), _) => key.platform.is_some_and(|os| family.supports(os)),
        (None, _) => key.platform.is_none(),
    };
    if matches {
        check_state::switch(tx, switch).map_err(|e| store_failure(&e))?;
    }
    Ok(matches)
}

fn restore_staging_accepted_at(
    tx: &Transaction,
    ticket: &Ticket,
    proof: &RegressionRestore,
    now: Timestamp,
) -> Result<Timestamp, Response> {
    let accepted_at: Option<String> = tx
        .query_row(
            "SELECT accepted_at FROM candidate_receipts
         WHERE commit_sha = ?1 AND accepted_at IS NOT NULL",
            params![proof.staging.as_str()],
            |row| row.get(0),
        )
        .optional()
        .map_err(sql_failure)?;
    let Some(accepted_at) = accepted_at else {
        return Err(conflict(
            "the gate ran on an unaccepted staging commit. Run ignite land again",
            Some(ticket),
        ));
    };
    let accepted_at = Timestamp::parse(&accepted_at)
        .map_err(|e| Response::json(500, &json!({"error": e.to_string()})))?;
    let latest: Option<String> = tx
        .query_row(
            "SELECT commit_sha FROM candidate_receipts WHERE accepted_at IS NOT NULL
         ORDER BY accepted_at DESC, commit_sha DESC LIMIT 1",
            [],
            |row| row.get(0),
        )
        .optional()
        .map_err(sql_failure)?;
    let max_age_s = ignite_core::config::Land::default().max_base_age_hours * 3600.0;
    if latest.as_deref() != Some(proof.staging.as_str())
        && now.seconds_since(accepted_at) > max_age_s
    {
        return Err(conflict(
            "the gate ran on a staging commit older than the base age limit. Run ignite land again",
            Some(ticket),
        ));
    }
    Ok(accepted_at)
}

fn ensure_after_switch_off(
    tx: &Transaction,
    ticket: &Ticket,
    check: &CheckName,
    accepted_at: Timestamp,
) -> Result<(), Response> {
    let switched_off_at: Option<String> = tx
        .query_row(
            "SELECT at FROM check_state_changes
         WHERE check_name = ?1 AND state = 'off'
         ORDER BY id DESC LIMIT 1",
            params![check.as_str()],
            |row| row.get(0),
        )
        .optional()
        .map_err(sql_failure)?;
    if let Some(off_at) = switched_off_at {
        let off_at = Timestamp::parse(&off_at)
            .map_err(|e| Response::json(500, &json!({"error": e.to_string()})))?;
        if accepted_at < off_at {
            return Err(conflict(
                &format!(
                    "the gate ran on a staging commit from before {check} was switched off. Run ignite land again"
                ),
                Some(ticket),
            ));
        }
    }
    Ok(())
}

/// Settle a gate run on staging without a push. Accepts any accepted staging commit in
/// `candidate_receipts` that is at least as recent as each check's switch-off and, when
/// `staging` has moved since, within the default `max_base_age_hours` window. If a later
/// commit on `staging` broke the check again, tip verification catches it as it does for
/// any other commit.
pub(crate) fn restore(
    conn: &mut Connection,
    writer: &crate::auth::Writer,
    proof: &RegressionRestore,
    now: Timestamp,
) -> Result<Response, Response> {
    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(sql_failure)?;
    let id = proof.ticket.as_str();
    let ticket = load(&tx, id)?;
    super::holds(&ticket, &proof.session)?;
    if ticket.machine.as_ref() != Some(&writer.machine) {
        return Err(conflict(
            "the gate must run on the machine holding the ticket",
            Some(&ticket),
        ));
    }
    let accepted_at = restore_staging_accepted_at(&tx, &ticket, proof, now)?;
    if proof.passes.is_empty() {
        return Err(conflict(
            "the gate reported no passing checks",
            Some(&ticket),
        ));
    }
    let families = super::family_platforms(&tx).map_err(|e| store_failure(&e))?;
    for key in &proof.passes {
        ensure_after_switch_off(&tx, &ticket, &key.check, accepted_at)?;
        let note = format!(
            "The gate passed on staging {} with input hash {}.",
            proof.staging, key.hash
        );
        let switch = Switch {
            check: key.check.as_str(),
            state: CheckState::On,
            actor: proof.session.as_str(),
            machine: writer.machine.as_str(),
            note: &note,
            ticket: Some(id),
            at: now,
        };
        if !switch_proven(&tx, &ticket, key, &families, &switch)? {
            return Err(conflict(
                &format!(
                    "{} needs a pass on its owner's required platform",
                    key.check
                ),
                Some(&ticket),
            ));
        }
        tips::regression_fixed(&tx, key.check.as_str()).map_err(|e| store_failure(&e))?;
    }
    if !unproven_off_checks(&tx, id)?.is_empty() {
        return Err(conflict(
            "the gate did not prove every held check. Run ignite land again",
            Some(&ticket),
        ));
    }
    tx.commit().map_err(sql_failure)?;
    Ok(super::done())
}
