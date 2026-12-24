//! A verified repair and its staging copy share a source, even if other
//! repairs advance the train before the integration lease becomes available.

use ignite_core::ids::{CheckName, Commit, MachineId};
use ignite_core::pins::machine_label;
use ignite_core::protocol::emergency::EmergencyScope;
use ignite_core::protocol::hub::ResultKey;
use ignite_core::protocol::tickets::{
    BatchRequest, CULPRIT_AFFINITY_KEY, CliLanding, CulpritAffinity, Operation as Edit,
    TicketFields, TicketType, cli_provider,
};
use ignite_core::shares::URGENT_TICKET_ALLOCATION;
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::{
    ADAPTATION_KEY, Append,
    BranchDisposition::{Adaptation, Applied, Equivalent, Pending},
    Disposition, Effect, Lease, Mutation, Observation, Operation, Record, Response,
};
use rusqlite::{Connection, Transaction, params};

use super::{authorize, decode, dispositions, effect, json, reject, sql_id};
use crate::Result;
use crate::hub::{batch, candidate_round, emergency, fleet};

pub(crate) fn next(conn: &Connection, train: &Record) -> Result<Option<Disposition>> {
    Ok(dispositions(conn, train.pin.train)?
        .into_iter()
        .filter(|d| d.staging == Pending && d.train == Applied(d.source.clone()))
        .min_by_key(|d| d.pin.generation))
}

fn pending(conn: &Connection, train: &Record, op: &Operation) -> Result<Disposition> {
    next(conn, train)?
        .filter(|d| *op == Operation::Propagate(d.source.clone()))
        .ok_or_else(|| reject("the repair is not next for staging"))
}

fn original(conn: &Connection, decision: &Disposition) -> Result<(Box<Append>, MachineId)> {
    let text: String = conn.query_row(
        "SELECT effect_json FROM train_effects WHERE train=?1 AND generation=?2
         AND json_extract(effect_json,'$.finalized_at') IS NOT NULL
         AND json_extract(effect_json,'$.intent.target')=?3
         AND json_type(effect_json,'$.repair')='object'",
        params![
            sql_id(decision.pin.train.0)?,
            sql_id(decision.pin.generation - 1)?,
            decision.source.as_str()
        ],
        |row| row.get(0),
    )?;
    let entry: Effect = decode(&text)?;
    entry
        .repair
        .filter(|r| r.ticket == decision.owner && r.work.commits.last() == Some(&decision.source))
        .map(|repair| (repair, entry.intent.lease.writer))
        .ok_or_else(|| reject("the queued repair has no matching confirmed range"))
}

pub(crate) fn claimed(
    tx: &Transaction<'_>,
    train: &Record,
    op: &Operation,
    response: &mut Response,
) -> Result<()> {
    let decision = pending(tx, train, op)?;
    response.forward = Some(original(tx, &decision)?.0);
    // A fenced push is history. Only an unfinished one needs observation.
    response.effect = response.effect.take().filter(|e| e.finalized_at.is_none());
    Ok(())
}

pub(super) fn update(tx: &Transaction<'_>, decision: &Disposition) -> Result<()> {
    tx.execute(
        "UPDATE train_dispositions SET disposition_json=?3 WHERE train=?1 AND source=?2",
        params![
            sql_id(decision.pin.train.0)?,
            decision.source.as_str(),
            json(decision)?
        ],
    )?;
    Ok(())
}

pub(super) fn store(tx: &Transaction<'_>, entry: &Effect) -> Result<()> {
    let id = entry.intent.id();
    tx.execute(
        "UPDATE train_effects SET effect_json=?4 WHERE train=?1 AND generation=?2 AND operation=?3",
        params![
            sql_id(id.train.0)?,
            sql_id(id.generation)?,
            json(&id.operation)?,
            json(entry)?
        ],
    )?;
    Ok(())
}

pub(crate) fn begin(
    tx: &Transaction<'_>,
    mutation: &Mutation,
    passes: &[ResultKey],
    displaced: &[CheckName],
    now: Timestamp,
    response: &mut Response,
) -> Result<()> {
    let (train, op) = authorize(tx, &mutation.lease, now)?;
    let mut decision = pending(tx, &train, &op)?;
    // Upkeep freezes ordinary landings until the train drains the cohort.
    // A manual landing stop or a full pause still fences the staging write.
    if op != mutation.operation
        || emergency::in_force(tx, now)?
            .is_some_and(|e| e.scope != EmergencyScope::Landings || e.until_master_holds.is_none())
    {
        return Err(reject("the staging write is not authorized"));
    }
    let base = mutation
        .expected_ref
        .as_ref()
        .ok_or_else(|| reject("missing staging tip"))?;
    if *base == mutation.target {
        let saved = effect(tx, &mutation.id())?;
        if passes.is_empty()
            || saved.is_some_and(|e| e.finalized_at.is_none())
            || decision.evidence.iter().any(|failed| {
                !passes
                    .iter()
                    .any(|key| key.check == failed.check && key.platform == failed.platform)
            })
        {
            return Err(reject(
                "equivalence requires covering passes and no unresolved push",
            ));
        }
        decision.staging = Equivalent(base.clone());
        decision.evidence = passes.to_vec();
        return update(tx, &decision);
    }

    staging_intent(tx, mutation, displaced, now, response)
}

/// A rejected conditional write can be replaced only after staging moved.
/// Preserve the previous base and observation with the replacement intent.
pub(super) fn staging_intent(
    tx: &Transaction<'_>,
    mutation: &Mutation,
    displaced: &[CheckName],
    now: Timestamp,
    response: &mut Response,
) -> Result<()> {
    let id = mutation.id();
    let saved = effect(tx, &id)?;
    let mut races = Vec::new();
    if let Some(old) = saved.filter(|e| e.finalized_at.is_some()) {
        let observation = old
            .observed
            .ok_or_else(|| reject("missing staging observation"))?;
        if observation.remote == Some(old.intent.target.clone())
            || old.intent.expected_ref == mutation.expected_ref
            || old.intent.target == mutation.target
        {
            return Err(reject(
                "a staging retry needs a fresh base and a fresh gate",
            ));
        }
        races = old.races;
        races.push((old.intent, observation));
        tx.execute(
            "DELETE FROM train_effects WHERE train=?1 AND generation=?2 AND operation=?3",
            params![
                sql_id(id.train.0)?,
                sql_id(id.generation)?,
                json(&id.operation)?
            ],
        )?;
    }
    response.push_authorized = super::intent(tx, mutation, now)? == super::Intent::New;
    let mut entry = effect(tx, &id)?.expect("recorded intent");
    if response.push_authorized {
        entry.races = races;
        entry.displaced_catches = displaced.to_vec();
        store(tx, &entry)?;
    }
    response.effect = Some(entry);
    Ok(())
}

pub(crate) fn finish(
    tx: &Transaction<'_>,
    train: &Record,
    entry: &Effect,
    now: Timestamp,
) -> Result<()> {
    let mut decision = pending(tx, train, &entry.intent.operation)?;
    let target = &entry.intent.target;
    decision.staging = Applied(target.clone());
    candidate_round::accept(tx, target, now, true)?;
    candidate_round::accept_catches(tx, target, &entry.displaced_catches, now)?;
    update(tx, &decision)
}

/// Why a repair could not be copied to staging, as its adaptation ticket says it.
pub(crate) struct Refusal<'a> {
    reason: &'a str,
    /// See [`ignite_core::tipround::shared::train::Action::ForwardFailed`].
    conflicts: Option<&'a [String]>,
}

impl<'a> Refusal<'a> {
    pub(crate) fn new(reason: &'a str, conflicts: Option<&'a [String]>) -> Self {
        Self { reason, conflicts }
    }
}

/// A different remote base fences a conditional push. Retire its lease too,
/// so a delayed report cannot settle the next attempt under the same effect ID.
pub(crate) fn failed(
    tx: &mut Transaction<'_>,
    lease: &Lease,
    base: &Commit,
    target: Option<&Commit>,
    remote: &Commit,
    Refusal { reason, conflicts }: Refusal<'_>,
    now: Timestamp,
) -> Result<()> {
    let (train, op) = authorize(tx, lease, now)?;
    let mut decision = pending(tx, &train, &op)?;
    if let Some(mut entry) = super::unfinished(tx, train.pin.train)? {
        if entry.intent.operation != op
            || entry.intent.expected_ref.as_ref() != Some(base)
            || target != Some(&entry.intent.target)
            || remote == &entry.intent.target
        {
            return Err(reject(
                "the staging refusal does not match the recorded push",
            ));
        }
        entry.observed = Some(Observation {
            at: now,
            remote: Some(remote.clone()),
        });
        entry.finalized_at = Some(now);
        store(tx, &entry)?;
        if remote != base {
            return super::release(tx, lease, now);
        }
    } else if target.is_some() || remote != base {
        return Err(reject("the failed gate is not for this staging tip"));
    }

    // Create the owner in the same transaction. An upkeep pass may run
    // after shipment, when the original repair ticket is already sealed.
    let (repair, writer) = original(tx, &decision)?;
    let source = &decision.source;
    let author = &repair.session;
    let files = repair.work.files.join(", ");
    let body = format!(
        "The release repair {source} by {author} could not land on staging at {base}. {reason}\n\n\
         Adapt the change from {} to {source} to current staging and run the covering checks. \
         The repair changed these files: {files}. \
         If another ticket already landed the repair on staging, close with `ignite close \
         -m \"<reason>\" --replaced-by <commit>`.\n\n{}",
        repair.target.pin.head, repair.work.note
    );
    let labels = vec![
        "hub".into(),
        ignite_core::protocol::tickets::TRAIN_ADAPTATION_LABEL.into(),
        "tier:high".into(),
        // A cloud session's daemon cannot ask the hub what an adaptation's gate must run
        // (`gate::terms`), so its landing would skip the checks that the repair fixed.
        "needs:fleet".into(),
    ];
    let mut metadata = std::collections::BTreeMap::from([(
        ADAPTATION_KEY.to_owned(),
        serde_json::json!({
            "author": author, "ticket": decision.owner, "source":source, "train":train.pin.train,
            "commits": repair.work.commits, "base":base, "reason":reason,
            "conflicts": conflicts
        }),
    )]);
    // A closed session cannot claim a new ticket. Its retained transcript is only a preference,
    // which dispatch weighs against the speed of the machines that are free, because the next
    // train cannot be cut until this ticket lands. In December 2026 the adaptations of trains 25,
    // 33 and 34 waited 43 to 60 minutes for a worker. A `machine:` label had pinned train 34's to
    // the slowest machine, which was full.
    if let Some(provider) = cli_provider(author)
        && let Some(name) = fleet::name_of(tx, writer.as_str())?
    {
        let affinity = CulpritAffinity {
            landing: CliLanding {
                machine: writer,
                provider: provider.into(),
            },
            machine_label: machine_label(&name),
            added_label: false,
        };
        metadata.insert(CULPRIT_AFFINITY_KEY.into(), serde_json::json!(affinity));
    }
    let fields = TicketFields {
        title: Some(format!(
            "Adapt release train {} repair {source} to staging",
            train.pin.train.0
        )),
        body: Some(body),
        acceptance: Some(
            "Staging contains the repair and passes the covering checks and landing gate.".into(),
        ),
        priority: Some(0),
        allocation: Some(Some(URGENT_TICKET_ALLOCATION)),
        ticket_type: Some(TicketType::Bug),
        fallback: Some(true),
        labels: Some(labels),
        metadata: Some(metadata),
        ..Default::default()
    };
    let request = BatchRequest {
        preconditions: vec![],
        ops: vec![Edit::Create {
            fields,
            parent: None,
            deps: vec![],
            request_key: None,
        }],
    };
    let batch::BatchOutcome::Applied(reply) =
        batch::apply_automatic_in(tx, &request, "ignite", lease.writer.as_str(), now)?
    else {
        return Err(reject("the staging adaptation could not be filed"));
    };
    decision.staging = Adaptation(reply.results[0].id.clone());
    update(tx, &decision)
}
