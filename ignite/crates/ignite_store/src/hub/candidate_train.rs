//! The shared route serializes cuts, verifier attempts and remote observations.
//! A platform owns its checks. A separate operation lease owns each Git effect.

use ignite_core::config::Os;
use ignite_core::ids::MachineId;
use ignite_core::protocol::hub::{TipClaim, TipClaimReply};
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::{
    Action, BranchDisposition, Effect, EffectId, Lease, Operation, Phase, Pin, Record, Remedy,
    Response, Rollback, RoundOutcome, Status, VERSION,
};
use ignite_core::tipround::shared::{Command, Policy, Reply};
use rusqlite::{Connection, Transaction, TransactionBehavior, params};

use super::{CANDIDATE_KEY, KEY, State, attempt, meta};
use crate::hub::{tips, train};
use crate::{Result, StoreError};

#[path = "train_selection.rs"]
mod selection;
pub(crate) use selection::joined;
#[path = "train_verifier.rs"]
mod verifier;

fn reject(reason: &str) -> StoreError {
    StoreError::Rejected(reason.into())
}

fn require_roster(conn: &Connection, policy: &Policy) -> Result<()> {
    let mut registered = conn.prepare_cached(
        "SELECT EXISTS(SELECT 1 FROM machines WHERE name=?1 COLLATE NOCASE AND os=?2
         AND replaced_by IS NULL AND train_version=?3)",
    )?;
    for (os, name) in &policy.candidate.canonical_hosts {
        if name.trim().is_empty()
            || !registered
                .query_row(params![name, os.as_str(), VERSION], |r| r.get::<_, bool>(0))?
        {
            return Err(reject(&format!(
                "Update the canonical {os} verifier {name} and confirm a heartbeat with train protocol {VERSION}."
            )));
        }
    }
    Ok(())
}

/// Keep the previous roster and train authority while draining. A publication
/// without a capability cannot silently switch an upgraded hub back to legacy.
pub(super) fn publish(tx: &Transaction<'_>, policy: &Policy, now: Timestamp) -> Result<bool> {
    let prior = super::policy(tx)?;
    let old = prior.as_ref().and_then(|p| p.train.as_ref());
    if old.is_none() && policy.train.is_none() {
        return Ok(true);
    }
    if policy.train_version != Some(VERSION) {
        return Err(reject("a compatible train policy is required"));
    }
    if let Some(settings) = &policy.train
        && (!policy.candidate.enabled
            || policy.candidate.canonical_hosts.is_empty()
            || settings.interval_hours == 0
            || !24_u32.is_multiple_of(settings.interval_hours)
            || settings.defer_after_minutes == 0
            || settings.reference.is_empty())
    {
        return Err(reject("invalid train schedule or canonical roster"));
    }
    if policy.train.is_some() {
        require_roster(tx, policy)?;
        if old.is_none() && tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM leases WHERE expires_at>?1 AND json_extract(payload,'$.class')='tip')",
            [now.to_string()], |r| r.get::<_, bool>(0)
        )? {
            return Err(reject("a legacy tip writer still holds the staging lease"));
        }
    }
    let status = train::status(tx)?;
    if status.active.is_none() {
        train::policy_hash::reset(tx)?;
    }
    if let Some(active) = &status.active {
        if policy.train.is_none() {
            if status.rollback.is_none() {
                train::change_policy(tx, &active.pin, true, "", now)?;
            }
            return Ok(false);
        }
        if old.map(|s| &s.reference) != policy.train.as_ref().map(|s| &s.reference) {
            return Err(reject("the active train still owns its configured ref"));
        }
        // A schedule change alone is stored below without a new generation, and the train
        // keeps the policy hash its evidence was listed under.
        match prior.as_ref() {
            Some(prior) if prior.same_train_evidence(policy) && status.rollback.is_none() => {
                train::policy_hash::keep(tx, prior)?;
            }
            _ => {
                let cause = match prior.as_ref() {
                    _ if status.rollback.is_some() => {
                        "a policy was published while the train was rolling back".to_owned()
                    }
                    Some(prior) => format!(
                        "the published policy changed {}",
                        prior.train_evidence_changes(policy).join(", ")
                    ),
                    None => "a policy was published with no earlier policy".to_owned(),
                };
                train::change_policy(tx, &active.pin, false, &cause, now)?;
                tx.execute("DELETE FROM meta WHERE key=?1", [KEY])?;
                train::policy_hash::reset(tx)?;
            }
        }
    } else if policy.train.is_some()
        && matches!(
            status.rollback,
            Some(Rollback::Blocked(_) | Rollback::Draining)
        )
    {
        // A retired cut never moved master. If trains return before legacy
        // publication, the next cut still needs a fresh activation snapshot.
        if status.rollback == Some(Rollback::Draining) {
            train::rollback::mark(tx, &Rollback::Safe)?;
            tx.execute("DELETE FROM meta WHERE key=?1", [selection::CURSOR])?;
        } else {
            tx.execute("UPDATE train_records SET rollback_json=NULL WHERE id=(SELECT max(id) FROM train_records)", [])?;
        }
    } else if old.is_some() != policy.train.is_some() {
        if policy.train.is_none() {
            if train::rollback::excluded(tx)? {
                return Ok(false);
            }
            train::rollback::mark(tx, &Rollback::Safe)?;
            tx.execute(
                "UPDATE candidate_receipts SET train_pending=NULL WHERE train_pending > 0",
                [],
            )?;
        }
        tx.execute(
            "DELETE FROM meta WHERE key IN (?1,?2,?3)",
            params![KEY, CANDIDATE_KEY, selection::CURSOR],
        )?;
    }
    Ok(true)
}

fn writer(
    conn: &Connection,
    machine: &MachineId,
    policy: &Policy,
    action: &Action,
) -> Result<Option<Os>> {
    // An authenticated ticket holder needs no verifier privileges. Observation
    // still requires the exact live lease issued to this machine.
    if matches!(
        action,
        Action::Append(_) | Action::Remedy { .. } | Action::Show
    ) || matches!(action, Action::Observed {lease, effect, ..}
            if lease.writer == *machine && matches!(effect.operation, Operation::Repair(_)))
    {
        return Ok(None);
    }
    if train::portable::is_helper_action(action) {
        return train::portable::require_roster(conn, machine, policy).map(|()| None);
    }
    // The roster can change after the last pass. A downgrade prevents a
    // new publication but cannot strand the observation of an earlier push.
    if matches!(action, Action::Intent(m) if m.operation == Operation::Promote) {
        require_roster(conn, policy)?;
    }
    let platform = attempt::canonical(conn, machine, policy)?;
    let lease = match action {
        Action::Round(RoundOutcome { platform: os, .. })
        | Action::Poll { platform: os, .. }
        | Action::Claim {
            operation: Operation::Verify(os) | Operation::Attribute(os) | Operation::Recheck(os),
            ..
        } => {
            if *os != platform {
                return Err(reject("a train verifier cannot act for another platform"));
            }
            None
        }
        Action::Claim { .. }
        | Action::Diverged { .. }
        | Action::Append(_)
        | Action::Remedy { .. }
        | Action::Show
        | Action::PortableTake { .. }
        | Action::PortableRenew { .. }
        | Action::PortableDone { .. } => None,
        Action::Intent(mutation)
        | Action::Forward { mutation, .. }
        | Action::Adopt { mutation, .. }
        | Action::Defer { mutation, .. } => Some(&mutation.lease),
        Action::BrokenBuild { lease, .. }
        | Action::JoinBlocked { lease, .. }
        | Action::JoinStep { lease, .. }
        | Action::ExclusionBlocked { lease, .. }
        | Action::ForwardFailed { lease, .. }
        | Action::AdoptConflict { lease, .. }
        | Action::VerificationBlocked { lease, .. }
        | Action::Retain { lease, .. }
        | Action::Rechecked { lease, .. }
        | Action::Renew(lease)
        | Action::Held(lease)
        | Action::Batch { lease, .. }
        | Action::BatchPair { lease, .. }
        | Action::Observed { lease, .. }
        | Action::Verify { lease, .. }
        | Action::Evidence { lease, .. }
        | Action::EvidencePart { lease, .. }
        | Action::Partial { lease, .. }
        | Action::Disposition { lease, .. }
        | Action::PortableQueue { lease, .. } => Some(lease),
    };
    if lease.is_some_and(|l| l.writer != *machine) {
        return Err(reject("the authenticated writer does not own this lease"));
    }
    Ok(Some(platform))
}

fn verifier(platform: Option<Os>) -> Result<Os> {
    platform.ok_or_else(|| reject("a canonical verifier is required"))
}

fn claimable(record: &Record, operation: &Operation) -> bool {
    match operation {
        Operation::Cut => record.phase == Phase::Preparing,
        Operation::Verify(_) | Operation::Exclude(_) | Operation::Recheck(_) => {
            record.phase == Phase::Verifying
        }
        Operation::Promote => record.phase == Phase::Promoting,
        Operation::Reconcile => record.phase == Phase::Reconciling,
        Operation::Attribute(_) | Operation::Repair(_) | Operation::RevertTrain(_) => {
            record.phase == Phase::Repairing
        }
        Operation::Propagate(_) | Operation::RevertStaging(_) => matches!(
            record.phase,
            Phase::Repairing | Phase::Verifying | Phase::Reconciling
        ),
    }
}

fn require_claim(
    tx: &Transaction<'_>,
    record: &Record,
    operation: &Operation,
    response: &mut Response,
) -> Result<()> {
    // A canonical verifier applies an adaptation that the train owes once it is on staging.
    if matches!(operation, Operation::Repair(_))
        && let Some(landed) = train::owed::next(tx, record)?
        && landed.operation() == *operation
    {
        response.forward = Some(landed.repair(tx, record, &response.reference)?);
        return Ok(());
    }
    if !claimable(record, operation) {
        return Err(reject("the operation does not match the train phase"));
    }
    if let Operation::Recheck(os) = operation
        && record.owes_recheck(*os).is_none()
    {
        return Err(reject("this platform owes the train no recheck"));
    }
    if matches!(operation, Operation::Verify(_) | Operation::Exclude(_)) {
        let plan = train::restoration::plan(tx, record.pin.train)?;
        if matches!(operation, Operation::Verify(_)) {
            if !plan.verifiable() {
                return Err(reject("resolve the train exclusions before verification"));
            }
            response.rechecks = plan.rechecks();
            if let Operation::Verify(os) = operation {
                response.obligations = train::earlier_obligations(tx, &record.pin, *os)?;
                response.earlier_failures = train::earlier_failures(tx, &record.pin, *os)?;
                response.switched_off = train::switch_offs::checks(tx, record.pin.train)?;
                for check in train::owed::checks(record, *os) {
                    for names in [&mut response.obligations, &mut response.earlier_failures] {
                        if !names.contains(check) {
                            names.push(check.clone());
                        }
                    }
                }
            }
        } else {
            if plan.pending_staging || plan.operation().as_ref() != Some(operation) {
                return Err(reject("this exclusion is not pending"));
            }
            if let (Operation::Exclude(source), Some(conflict)) =
                (operation, &record.exclusion_conflict)
                && conflict.holds(&record.pin.head, source)
            {
                return Err(reject(&format!(
                    "this exclusion already conflicted at this head, and {} owns its repair",
                    conflict.owner
                )));
            }
            response.exclusions = plan.undo;
        }
    }
    // Only Append can authorize a repair. A canonical host may
    // take over its lease solely to settle a recorded intent.
    if matches!(operation, Operation::Repair(_))
        && train::unfinished(tx, record.pin.train)?.is_none_or(|e| e.intent.operation != *operation)
    {
        return Err(reject("a new repair requires a claimed ticket"));
    }
    Ok(())
}

fn drain(tx: &Transaction<'_>, active: Option<&Record>, action: &Action) -> Result<()> {
    if matches!(action, Action::Poll { .. } | Action::Diverged { .. }) {
        return Ok(());
    }
    let record = active.ok_or_else(|| reject("train cuts are disabled"))?;
    let pending = train::unfinished(tx, record.pin.train)?;
    let permitted = match action {
        Action::Claim { operation, .. } => {
            pending
                .as_ref()
                .is_some_and(|e| e.intent.operation == *operation)
                || train::rollback::recovery(operation)
                || (record.phase == Phase::Reconciling && *operation == Operation::Reconcile)
        }
        Action::Observed { .. }
        | Action::JoinBlocked { .. }
        | Action::JoinStep { .. }
        | Action::Renew(_)
        | Action::Forward { .. }
        | Action::ForwardFailed { .. }
        | Action::Retain { .. } => true,
        Action::Intent(m) => {
            (record.phase == Phase::Reconciling && m.operation == Operation::Reconcile)
                || matches!(m.operation, Operation::RevertStaging(_))
        }
        _ => false,
    };
    if permitted {
        Ok(())
    } else {
        Err(reject("the train is draining outstanding writes"))
    }
}

fn response_for(policy: &Policy) -> Response {
    Response {
        version: VERSION,
        status: Status::default(),
        reference: policy
            .train
            .as_ref()
            .expect("train policy")
            .reference
            .clone(),
        joined: None,
        policy_hash: None,
        push_authorized: false,
        train_commits: vec![],
        recovery: None,
        batch: None,
        lease: None,
        effect: None,
        forward: None,
        groups: Vec::new(),
        exclusions: Vec::new(),
        rechecks: Vec::new(),
        obligations: Vec::new(),
        earlier_failures: Vec::new(),
        switched_off: Vec::new(),
        attributed: Vec::new(),
        dispositions: Vec::new(),
        evidence: Vec::new(),
        evidence_counts: Vec::new(),
        verifiers: std::collections::BTreeSet::new(),
        report: None,
        journal: Vec::new(),
        remedies: Vec::new(),
        evidence_parts: Vec::new(),
        refused: Vec::new(),
        generations: Vec::new(),
        join_steps: Vec::new(),
        portable: None,
    }
}

/// What a refused train request leaves behind once its transaction has rolled back: the refusal
/// of a repair as too wide, which upkeep settles (see `train::deadline`).
pub(super) fn keep_refusal(
    conn: &mut Connection,
    command: &Command,
    error: &StoreError,
    now: Timestamp,
) -> Result<()> {
    let Command::Train(request) = command else {
        return Ok(());
    };
    let Action::Append(append) = &request.action else {
        return Ok(());
    };
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    train::repairs::keep_refusal(&tx, append, error, now)?;
    tx.commit()?;
    Ok(())
}

pub(super) fn apply(
    tx: &mut Transaction<'_>,
    machine: Option<&MachineId>,
    command: &Command,
    policy: Policy,
    state: State,
    now: Timestamp,
) -> Result<Reply> {
    let Command::Train(request) = command else {
        return Err(reject("this hub requires train requests"));
    };
    if policy.train.is_none() || policy.train_version != Some(VERSION) || request.version != VERSION
    {
        return Err(reject("train requests are disabled or incompatible"));
    }
    let machine = machine.ok_or_else(|| reject("a train requires an authenticated writer"))?;
    if matches!(request.action, Action::Show) {
        // Any registered machine may read the train, even while it drains.
        let mut response = response_for(&policy);
        train::remedies::show(tx, &policy, now, &mut response)?;
        return Ok(Reply {
            train: Some(Box::new(response)),
            ..Reply::default()
        });
    }
    if let Action::Held(lease) = &request.action {
        return Ok(Reply {
            train: Some(Box::new(held(tx, machine, &policy, lease, now)?)),
            ..Reply::default()
        });
    }
    act(tx, machine, &request.action, policy, state, now)
}

/// A verifier asks between renewals whether its lease still holds, so a recut or a repair that
/// moves the train to a new generation stops the old generation's work within one tick of its
/// renewal timer instead of at the next renewal, up to half a lease later. Release train 4 lost
/// 19 minutes this way on December 16: upkeep recut it moments after a round claimed the old
/// generation, and the round ran batches for the retired generation until its renewal failed.
fn held(
    tx: &Transaction<'_>,
    machine: &MachineId,
    policy: &Policy,
    lease: &Lease,
    now: Timestamp,
) -> Result<Response> {
    let mut response = response_for(policy);
    response.status = train::status(tx)?;
    response.lease = match train::authorize(tx, lease, now) {
        Ok(_) => (lease.writer == *machine).then(|| lease.clone()),
        Err(StoreError::Rejected(_)) => None,
        Err(error) => return Err(error),
    };
    Ok(response)
}

fn act(
    tx: &mut Transaction<'_>,
    machine: &MachineId,
    action: &Action,
    policy: Policy,
    mut state: State,
    now: Timestamp,
) -> Result<Reply> {
    let platform = writer(tx, machine, &policy, action)?;
    // A diagnostic may arrive after the last verdict advanced the train.
    // Never run selection or change the shared verifier state for it.
    if let Action::Round(round) = action {
        train::save_round(tx, round)?;
        return Ok(Reply {
            train: Some(Box::new(Response {
                status: train::status(tx)?,
                ..response_for(&policy)
            })),
            ..Reply::default()
        });
    }
    state.status.policy = policy;
    apply_operation(tx, machine, action, platform, state, now)
}

fn apply_operation(
    tx: &mut Transaction<'_>,
    machine: &MachineId,
    action: &Action,
    platform: Option<Os>,
    mut state: State,
    now: Timestamp,
) -> Result<Reply> {
    let mut status = train::status(tx)?;
    let draining = matches!(
        status.rollback,
        Some(Rollback::Draining | Rollback::Blocked(_))
    );
    if draining {
        drain(tx, status.active.as_ref(), action)?;
    }
    let mut reply = Reply::default();
    let mut response = response_for(&state.status.policy);
    let mut carried = false;
    if let Action::Diverged { master, .. } = action {
        selection::require_shipped(tx, status.active.as_ref(), master)?;
    }
    if let Action::Poll {
        master,
        staging,
        history,
        ..
    }
    | Action::Diverged {
        master,
        staging,
        history,
    } = action
    {
        if !draining {
            selection::poll(tx, &mut state, master, staging, history, now)?;
            carried = settle_waits(tx, machine, now)?;
        } else if matches!(action, Action::Poll { .. })
            && let Some(record) = &status.active
        {
            train::rollback::poll(tx, record, master, staging, history, now)?;
        }
        status = train::status(tx)?;
    }
    if let Some(record) = status.active.as_ref() {
        sync(tx, &mut state, Some(record))?;
        execute(
            tx,
            &mut state,
            record,
            machine,
            platform,
            action,
            now,
            &mut reply,
            &mut response,
        )?;
    } else if !matches!(action, Action::Poll { .. }) {
        return Err(reject("there is no active train"));
    }
    let settles = !draining && (carried || settles_owed_work(action));
    refresh_status(tx, &mut state, settles, now, &mut response)?;
    if let Some(record) = &response.status.active {
        if matches!(action, Action::Poll { .. } | Action::Claim { .. }) {
            response.joined = selection::joined(tx)?;
            response.groups = train::groups(tx, record.pin.train)?;
            response.dispositions = train::dispositions(tx, record.pin.train)?;
            if response.effect.is_none() {
                response.effect = train::unfinished(tx, record.pin.train)?;
            }
        }
        if matches!(action, Action::Claim { .. } | Action::Evidence { .. }) {
            response.evidence = train::evidence(tx, &record.pin)?;
            response.attributed = train::deferral::attributed(tx, record)?;
        }
        let pending = match action {
            Action::Poll { history, .. } | Action::Diverged { history, .. } => {
                recovery(tx, record, history, verifier(platform)?, draining, now)?
            }
            _ => None,
        };
        // Replaying a repair onto staging, or undoing there a landing that the train already
        // undid, leaves the train ref alone, so a platform that has not finished the head is
        // offered its verification as well, and verifies first. On 2026-12-17 a repair generation got no macos round for over half an hour
        // while a Linux host gated the replay, and on 2026-12-23 train 32 got no verdict for 24
        // minutes because its only verifier gated the replay itself. The same evening
        // train 34 waited 30 minutes while its only verifier listed every check on staging to
        // undo a culprit there. A write whose push has begun leaves an unfinished effect, which
        // is observed before anything is verified.
        let may_verify = matches!(
            pending,
            None | Some(Operation::Propagate(_) | Operation::RevertStaging(_))
        );
        if let Some(op) = pending {
            response.recovery = offer_recovery(tx, record, op, machine, now)?;
        }
        if may_verify
            && let Action::Poll {
                remote, platform, ..
            } = action
            && !draining
            && record.phase == Phase::Verifying
            && remote.as_ref() == Some(&record.pin.head)
            && !state.status.completed.contains(platform)
            && state.status.policy.train_verifiers().contains_key(platform)
            && train::verification_due(record, *platform, now)
            && response.effect.is_none()
        {
            reply.selected = Some(record.pin.head.clone());
        }
    }
    meta::put(tx, KEY, &state)?;
    reply.train = Some(Box::new(response));
    Ok(reply)
}

/// Settles, on a poll, what the train waited for: adaptations of earlier trains that landed or
/// closed, and platforms that did not begin a recheck in time. Returns whether it carried an
/// adaptation.
fn settle_waits(tx: &mut Transaction<'_>, machine: &MachineId, now: Timestamp) -> Result<bool> {
    let Some(record) = train::status(tx)?.active else {
        return Ok(false);
    };
    let carried = train::owed::refresh(tx, &record)?;
    if let Some(record) = train::status(tx)?.active {
        train::recheck::expire(tx, record, machine, now)?;
    }
    Ok(carried)
}

/// Whether `action` can settle the last write or adaptation that a verified train waited for.
fn settles_owed_work(action: &Action) -> bool {
    matches!(
        action,
        Action::Forward { .. }
            | Action::ForwardFailed { .. }
            | Action::Observed { .. }
            | Action::Retain { .. }
            | Action::Adopt { .. }
            | Action::AdoptConflict { .. }
    )
}

fn refresh_status(
    tx: &Transaction<'_>,
    state: &mut State,
    settles: bool,
    now: Timestamp,
    response: &mut Response,
) -> Result<()> {
    response.status = train::status(tx)?;
    sync(tx, state, response.status.active.as_ref())?;
    if settles
        && let Some(record) = response.status.active.as_ref()
        && verifier::try_settle(tx, state, record, now)?
    {
        response.status = train::status(tx)?;
        sync(tx, state, response.status.active.as_ref())?;
    }
    Ok(())
}

/// A staging gate can span many polls. While its writer holds the lease,
/// peers must neither retry the claim nor start verification in its place.
fn offer_recovery(
    tx: &Transaction<'_>,
    record: &Record,
    operation: Operation,
    machine: &MachineId,
    now: Timestamp,
) -> Result<Option<Operation>> {
    let lease = train::live_lease(tx, &record.pin, &operation, now)?;
    Ok(lease
        .is_none_or(|lease| lease.writer == *machine)
        .then_some(operation))
}

fn recovery(
    tx: &Transaction<'_>,
    record: &Record,
    history: &[ignite_core::ids::Commit],
    platform: Os,
    draining: bool,
    now: Timestamp,
) -> Result<Option<Operation>> {
    match record.phase {
        Phase::Promoting if !draining || train::unfinished(tx, record.pin.train)?.is_some() => {
            Ok(Some(Operation::Promote))
        }
        Phase::Reconciling => Ok(train::history::adaptations_ready(tx, record, history, now)?
            .then_some(Operation::Reconcile)),
        _ if draining => {
            if let Some(effect) = train::unfinished(tx, record.pin.train)? {
                return Ok(Some(effect.intent.operation)
                    .filter(|op| !matches!(op, Operation::Cut | Operation::Repair(_))));
            }
            Ok(train::deferral::next(tx, record, platform, now)?.filter(train::rollback::recovery))
        }
        _ => match train::owed::next(tx, record)? {
            Some(landed) => Ok(Some(landed.operation())),
            None => train::deferral::next(tx, record, platform, now),
        },
    }
}

/// A changed generation invalidates every attempt, even on a return to the same SHA.
fn sync(tx: &Transaction<'_>, state: &mut State, record: Option<&Record>) -> Result<()> {
    // A platform counts as completed only while the hub still holds its finished evidence. If
    // the row was lost, the platform must verify again, or the generation could never finish.
    if let Some(record) = record.filter(|r| r.phase == Phase::Verifying) {
        let rows = train::evidence(tx, &record.pin)?;
        state.status.completed.retain(|platform| {
            rows.iter().any(|e| {
                e.platform == *platform
                    && e.listing_complete
                    && e.passed.len() + e.failed.len() == e.required.len()
            })
        });
    }
    if state.train_pin.as_ref() == record.map(|r| &r.pin) {
        return Ok(());
    }
    let status = &mut state.status;
    status.pinned = record.map(|r| r.pin.head.clone());
    status.completed.clear();
    status.blocked = None;
    let status = std::mem::take(status);
    *state = State {
        status,
        ..State::default()
    };
    if let Some(record) = record {
        tx.execute(
            "DELETE FROM tip_claims WHERE commit_sha=?1",
            [record.pin.head.as_str()],
        )?;
        state.train_pin = Some(record.pin.clone());
        state.last_master = Some(record.expected_master.clone());
        state.pin_history = train::groups(tx, record.pin.train)?
            .into_iter()
            .flat_map(|g| g.commits)
            .collect();
        state.reset_allowance(tx)?;
        state.migrate_prices();
    }
    Ok(())
}

/// A pair keeps the current batch leased even if a helper holds the next one.
/// The verifier can build both selections only when both claims succeed.
fn claim_batches(
    tx: &Connection,
    pin: &Pin,
    claim: &TipClaim,
    action: &Action,
    now: Timestamp,
) -> Result<TipClaimReply> {
    let ask = |one: &TipClaim, other| {
        train::portable::claim(tx, pin, one, other, now)?
            .map_or_else(|| tips::claim_batch(tx, one, now), Ok)
    };
    let Action::BatchPair { next, .. } = action else {
        return ask(claim, None);
    };
    let first = ask(claim, Some(*next))?;
    if !first.granted {
        return Ok(first);
    }
    let mut second = claim.clone();
    second.batch = *next;
    ask(&second, Some(claim.batch))
}

#[allow(clippy::too_many_arguments)]
fn execute(
    tx: &mut Transaction<'_>,
    state: &mut State,
    record: &Record,
    machine: &MachineId,
    platform: Option<Os>,
    action: &Action,
    now: Timestamp,
    reply: &mut Reply,
    response: &mut Response,
) -> Result<()> {
    let expiry = now.plus_seconds(tips::CLAIM_SECONDS);
    match action {
        Action::Poll { .. } | Action::Diverged { .. } => {}
        Action::Append(request) => train::repairs::append(tx, machine, request, response, now)?,
        Action::Remedy { .. } => operator_remedy(tx, state, machine, action, now)?,
        Action::Claim { pin, operation } => {
            grant_claim(tx, state, record, machine, pin, operation, now, response)?;
        }
        Action::Renew(lease) => response.lease = Some(train::renew(tx, lease, now, expiry)?),
        Action::Batch { lease, claim } | Action::BatchPair { lease, claim, .. } => {
            let (_, operation) = train::authorize(tx, lease, now)?;
            if operation != Operation::Verify(verifier(platform)?)
                || claim.commit != record.pin.head
                || claim.machine != *machine
            {
                return Err(reject("the batch is for a different verifier or commit"));
            }
            response.batch = Some(claim_batches(tx, &record.pin, claim, action, now)?);
        }
        Action::Verify { lease, request } => {
            *reply = verifier::verify(tx, state, verifier(platform)?, lease, request, now)?;
        }
        Action::Evidence { lease, .. } => {
            let os = verifier(platform)?;
            response.refused = verifier::report(tx, state, os, action, now)?;
            if record.verification_blocks.contains_key(&os) {
                train::clear_verification_block(tx, &lease.pin, os)?;
            }
        }
        Action::EvidencePart { lease, part } => {
            if let Some(whole) = evidence_part(tx, lease, part, now, response)? {
                execute(
                    tx, state, record, machine, platform, &whole, now, reply, response,
                )?;
            }
        }
        Action::Partial { lease, part } => {
            let policy = train::policy_hash::current(tx, &state.status.policy)?;
            train::partial::save(tx, lease, verifier(platform)?, part, &policy, now)?;
        }
        Action::VerificationBlocked { lease, reason } => {
            let os = verifier(platform)?;
            let (_, operation) = train::authorize(tx, lease, now)?;
            if record.phase != Phase::Verifying || operation != Operation::Verify(os) {
                return Err(reject("only a current verifier can block its train checks"));
            }
            train::set_blocked(tx, lease, Some(reason.clone()), now)?;
            train::release(tx, lease, now)?;
        }
        Action::BrokenBuild { .. } => {
            response.refused =
                verifier::report_broken_build(tx, state, verifier(platform)?, action, now)?;
        }
        Action::Forward {
            mutation,
            passes,
            displaced_catches,
        } => {
            train::propagation::begin(tx, mutation, passes, displaced_catches, now, response)?;
        }
        Action::JoinBlocked {
            lease,
            staging,
            reason,
        } => {
            train::history::blocked(tx, lease, staging, reason, now)?;
        }
        Action::JoinStep { lease, step } => train::join_steps::begin(tx, lease, *step, now)?,
        Action::ForwardFailed {
            lease,
            base,
            target,
            remote,
            reason,
            conflicts,
        } => {
            let why = train::propagation::Refusal::new(reason, conflicts.as_deref());
            train::propagation::failed(tx, lease, base, target.as_ref(), remote, why, now)?;
        }
        Action::PortableQueue { .. }
        | Action::PortableTake { .. }
        | Action::PortableRenew { .. }
        | Action::PortableDone { .. } => {
            train::portable::execute(tx, record, machine, platform, action, now, response)?;
        }
        Action::ExclusionBlocked {
            lease,
            reason,
            conflict,
        } => {
            let verifiers = state.status.policy.train_verifiers().into_keys().collect();
            let os = verifier(platform)?;
            exclusion_blocked(tx, record, lease, (reason, *conflict), os, &verifiers, now)?;
        }
        _ => journal(tx, record, platform, action, now, response)?,
    }
    Ok(())
}

/// Stores one part of a verifier's evidence. Returns the joined evidence once the hub holds
/// every part, for the caller to handle as [`Action::Evidence`].
fn evidence_part(
    tx: &Transaction<'_>,
    lease: &Lease,
    part: &ignite_core::tipround::shared::train::upload::Part,
    now: Timestamp,
    response: &mut Response,
) -> Result<Option<Action>> {
    Ok(match train::upload::receive(tx, lease, part, now)? {
        train::upload::Received::Held(held) => {
            response.evidence_parts = held;
            None
        }
        train::upload::Received::Joined(upload) => Some(Action::Evidence {
            lease: lease.clone(),
            evidence: upload.evidence,
            relisted: upload.relisted,
        }),
    })
}

#[allow(clippy::too_many_arguments)]
fn grant_claim(
    tx: &Transaction<'_>,
    state: &mut State,
    record: &Record,
    machine: &MachineId,
    pin: &Pin,
    operation: &Operation,
    now: Timestamp,
    response: &mut Response,
) -> Result<()> {
    require_claim(tx, record, operation, response)?;
    let expiry = now.plus_seconds(tips::CLAIM_SECONDS);
    let lease = train::claim(tx, pin, operation, machine, now, expiry)?;
    if let Operation::Verify(os) = operation {
        if !state.status.policy.train_verifiers().contains_key(os) {
            return Err(reject("this platform has no checks in the train"));
        }
        if state.status.completed.contains(os) {
            return Err(reject("this verifier has completed its train checks"));
        }
        response.policy_hash = Some(train::policy_hash::current(tx, &state.status.policy)?);
        state.observe_costs(tx)?;
        state.settle_slice(*os);
        state.attempts.remove(os);
        state.waiting_on_peers.remove(os);
        state.uncached_passes.remove(os);
    } else {
        response.effect = train::effect(
            tx,
            &EffectId {
                train: pin.train,
                generation: pin.generation,
                operation: operation.clone(),
            },
        )?;
    }
    if matches!(operation, Operation::Promote | Operation::Reconcile) {
        if *operation == Operation::Promote {
            train::history::require_seal(tx, record, &state.status.policy)?;
            response.policy_hash = Some(train::policy_hash::current(tx, &state.status.policy)?);
            response.verifiers = state.status.policy.train_verifiers().into_keys().collect();
        }
        response.train_commits = train::history::changes(tx, record)?;
        response.effect = response.effect.take().filter(|e| e.finalized_at.is_none());
    }
    if matches!(operation, Operation::Propagate(_)) {
        train::propagation::claimed(tx, record, operation, response)?;
    }
    response.lease = Some(lease);
    Ok(())
}

fn operator_remedy(
    tx: &Transaction<'_>,
    state: &mut State,
    machine: &MachineId,
    action: &Action,
    now: Timestamp,
) -> Result<()> {
    let Action::Remedy {
        pin,
        remedy,
        reason,
    } = action
    else {
        return Err(reject("expected a train remedy"));
    };
    if let Remedy::Relist(os) = remedy {
        if !state
            .status
            .policy
            .candidate
            .canonical_hosts
            .contains_key(os)
        {
            return Err(reject("no canonical verifier lists that platform"));
        }
        // A verifier that finished this pin is asked to verify it again.
        state.status.completed.remove(os);
    }
    train::remedies::apply(tx, pin, remedy.clone(), machine, reason, now)?;
    Ok(())
}

/// An exclusion was not pushed, for the given reason. When it `conflicted`, a retry at the same
/// head cannot succeed (see [`Action::ExclusionBlocked`]), so the hub hands it out there no more,
/// and holds the train only if the original failing checks do not pass at its head.
fn exclusion_blocked(
    tx: &mut Transaction<'_>,
    record: &Record,
    lease: &Lease,
    (reason, conflicted): (&str, bool),
    platform: Os,
    verifiers: &std::collections::BTreeSet<Os>,
    now: Timestamp,
) -> Result<()> {
    let (_, op) = train::authorize(tx, lease, now)?;
    let Operation::Exclude(source) = op else {
        return Err(reject("only an unpushed exclusion can be blocked"));
    };
    if train::unfinished(tx, record.pin.train)?.is_some() {
        return Err(reject("only an unpushed exclusion can be blocked"));
    }
    if conflicted {
        train::recheck::begin(tx, lease, &source, reason, platform, verifiers, now)?;
    } else {
        train::set_blocked(tx, lease, Some(reason.to_owned()), now)?;
    }
    train::release(tx, lease, now)
}

fn journal(
    tx: &mut Transaction<'_>,
    record: &Record,
    platform: Option<Os>,
    action: &Action,
    now: Timestamp,
    response: &mut Response,
) -> Result<()> {
    match action {
        Action::Adopt { mutation, commits } => {
            train::owed::begin(tx, mutation, commits, now, response)?;
        }
        Action::AdoptConflict { lease, files } => {
            train::owed::conflicted(tx, lease, files, now)?;
        }
        Action::Defer {
            mutation,
            sources,
            result,
            owner,
        } => {
            response.push_authorized = train::deferral::begin(
                tx,
                mutation,
                sources,
                result,
                owner,
                verifier(platform)?,
                now,
            )?;
            response.effect = train::effect(tx, &mutation.id())?;
        }
        Action::Rechecked {
            lease,
            passed,
            problems,
        } => {
            train::recheck::answered(tx, lease, passed, problems, now)?;
            train::release(tx, lease, now)?;
        }
        Action::Retain { lease, rejected_at } => {
            train::deferral::retain(tx, lease, rejected_at.as_ref(), now)?;
        }
        Action::Intent(mutation) => {
            begin(tx, record, mutation, now, response)?;
        }
        Action::Observed {
            lease,
            effect,
            remote,
        } => {
            if effect.operation == Operation::Promote {
                return Err(reject("report a promotion with its verified prefix"));
            }
            let completion = train::observe(tx, lease, effect, remote.as_ref(), now)?;
            response.effect = train::effect(tx, effect)?;
            if completion == train::Completion::Mismatch && effect.operation == Operation::Reconcile
            {
                let saved = response.effect.as_mut().expect("observed effect");
                train::history::moved(tx, lease, saved, now)?;
            }
            if completion == train::Completion::Finalized {
                let saved = response.effect.as_ref().expect("observed effect");
                finish(tx, record, saved, now)?;
            }
        }
        Action::Disposition { lease, disposition } => {
            let (_, operation) = train::authorize(tx, lease, now)?;
            if matches!(operation, Operation::Propagate(_))
                || train::dispositions(tx, record.pin.train)?.iter().any(|d| {
                    d.source == disposition.source
                        && d.staging == BranchDisposition::Pending
                        && matches!(&d.train, BranchDisposition::Applied(fix) if *fix == d.source)
                })
            {
                return Err(reject("report the staging gate or its observed push"));
            }
            if disposition.verified_replacement.is_some()
                || matches!(
                    operation,
                    Operation::Exclude(_) | Operation::RevertStaging(_) | Operation::RevertTrain(_)
                )
                || train::exclusions(tx)?
                    .iter()
                    .any(|d| d.source == disposition.source)
            {
                return Err(reject("only a verified train can settle an exclusion"));
            }
            train::save_disposition(tx, lease, disposition, false, now)?;
        }
        _ => return Err(reject("expected a train journal action")),
    }
    Ok(())
}

fn begin(
    tx: &Transaction<'_>,
    record: &Record,
    mutation: &ignite_core::tipround::shared::train::Mutation,
    now: Timestamp,
    response: &mut Response,
) -> Result<()> {
    if matches!(mutation.operation, Operation::Propagate(_)) {
        return Err(reject("a staging repair requires a fresh gate"));
    }
    if matches!(mutation.operation, Operation::RevertTrain(_)) {
        return Err(reject(
            "a train revert requires its landing groups and proof",
        ));
    }
    if let Operation::RevertStaging(source) = &mutation.operation {
        train::deferral::pending(tx, record, source)?;
    }
    if matches!(mutation.operation, Operation::Repair(_)) {
        return Err(reject("a repair push requires a gated append"));
    }
    if !claimable(record, &mutation.operation) {
        return Err(reject("the operation does not match the train phase"));
    }
    if matches!(
        mutation.operation,
        Operation::Promote | Operation::Reconcile
    ) {
        return train::history::begin(tx, record, mutation, now, response);
    }
    response.push_authorized = train::intent(tx, mutation, now)? == train::Intent::New;
    response.effect = train::effect(tx, &mutation.id())?;
    Ok(())
}

pub(super) fn settles_staging(command: &Command) -> bool {
    let Command::Train(request) = command else {
        return false;
    };
    match &request.action {
        Action::Retain { .. } => true,
        Action::Observed { effect, .. } => matches!(effect.operation, Operation::RevertStaging(_)),
        _ => false,
    }
}

/// Record the branch decision or receipt once, in the observation transaction.
fn finish(tx: &mut Transaction<'_>, record: &Record, saved: &Effect, now: Timestamp) -> Result<()> {
    let intent = &saved.intent;
    if let Some(repair) = &saved.repair {
        train::repairs::finish(tx, repair, &intent.lease.writer, now)?;
    }
    match intent.operation {
        Operation::Propagate(_) => train::propagation::finish(tx, record, saved, now)?,
        Operation::RevertStaging(_) => super::accept(tx, &intent.target, now, true)?,
        Operation::Reconcile => {
            let joined = if intent.expected_ref.as_ref() == Some(&intent.target) {
                &record.pin.head
            } else {
                &intent.target
            };
            selection::reconciled(tx, &record.pin.head, joined, now)?;
        }
        _ => {}
    }
    Ok(())
}

#[cfg(test)]
#[path = "candidate_train_tests.rs"]
mod tests;
