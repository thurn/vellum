//! A ticket when a release train has passed every check its verifiers listed but has not
//! shipped.
//!
//! On 2026-12-16 release train 2 stalled for almost two hours, from 3:08 AM to 4:56 AM Pacific.
//! Jarvis, its only macOS verifier, had passed all 335,979 checks it listed, but every round
//! reported the listing incomplete: the train asked for eleven witnesses whose checks later
//! commits had renamed or deleted, the verifier could not list them, and it waited for them
//! without saying so. Earlier that night release train 1 sat in its `promoting` phase from
//! 12:06 AM to 12:33 AM, because the hub's seal demanded Linux evidence that no host would post.
//! Neither stall had a failing check, a lost lease or a missing verifier, so no alarm fired: the
//! six-hour escalation stays quiet while a repair or a freeze owns the train, and a landings
//! freeze was in force. Justiciars checking the train found "no stalled verifier and no unowned
//! blocker" and left. A landing receipt from 9:04 AM Dec 15 waited fifteen and a half hours for
//! `master`.
//!
//! [`file`] looks at the active train in its verifying, repairing or promoting phase. When every
//! platform the train waits for (`Policy::train_verifiers`) has evidence for the current
//! generation with no failure and a pass for every check it listed, the train has nothing left
//! to run, and it should seal and promote within minutes. Upkeep records when it first saw that
//! state. When the state has held for [`FINISHED_SECONDS`] with the same obligation counts, it
//! files one P0 justiciar ticket for the generation, saying what the hub knows: the phase, each
//! platform's counts, whether each listing is complete, the hub's blocked reason and, for a
//! verifying train, what the hub waits for before it promotes ([`Holds`]). A listing
//! that grows restarts the wait, because a verifier that is still listing families is working.
//! The ticket clears once the train completes or moves to a new generation.

use std::fmt::Write as _;

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};

use ignite_core::protocol::tickets::{JUSTICIAR_LABEL, Ticket, TicketFields, TicketType};
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::{Phase, Record, TrainId};
use ignite_store::hub::train::holds::Holds;
use ignite_store::hub::{candidate_round, train};
use ignite_store::{Result, StoreError};

use super::clearing_kinds::Verdict;
use super::filing::{self, Filed, Filing, UPKEEP};
use super::parse_time;
use super::signature::Signature;

/// The signature category. The subject is `<train>.<generation>`.
pub(super) const CATEGORY: &str = "release-train-finished";

/// How long a finished train may wait to ship: 30 minutes. Sealing, promoting and
/// reconciling take a few minutes, and a verifier rounds again within minutes of its last
/// post, so half an hour is a fault rather than a train on its way.
pub const FINISHED_SECONDS: f64 = 30.0 * 60.0;

/// The `meta` key that holds when upkeep first saw the active train finished.
const SINCE_KEY: &str = "train_finished_since";

/// What one platform's evidence for the current generation says.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Counts {
    pub platform: String,
    pub listing_complete: bool,
    pub required: u64,
    pub passed: u64,
    pub failed: u64,
}

/// A finished state, and when upkeep first saw it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Since {
    train: u64,
    generation: u64,
    counts: Vec<Counts>,
    at: String,
}

/// Files the ticket for a train that has passed everything it listed for
/// [`FINISHED_SECONDS`] without shipping, and keeps the record of when that began.
pub(super) fn file(conn: &mut Connection, now: Timestamp) -> Result<Option<Filed>> {
    let Some((record, counts)) = finished(conn)? else {
        conn.execute("DELETE FROM meta WHERE key = ?1", [SINCE_KEY])?;
        return Ok(None);
    };
    let seen = since(conn)?.filter(|seen| {
        seen.train == record.pin.train.0
            && seen.generation == record.pin.generation
            && seen.counts == counts
    });
    let Some(seen) = seen else {
        let fresh = Since {
            train: record.pin.train.0,
            generation: record.pin.generation,
            counts,
            at: now.to_string(),
        };
        conn.execute(
            "INSERT INTO meta(key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![
                SINCE_KEY,
                serde_json::to_string(&fresh)
                    .map_err(|error| StoreError::Invalid(error.to_string()))?
            ],
        )?;
        return Ok(None);
    };
    let at = parse_time(&seen.at)?;
    let waited = now.seconds_since(at);
    if waited < FINISHED_SECONDS {
        return Ok(None);
    }
    let waits = if record.phase == Phase::Verifying {
        waiting_for(&Holds::read(conn, &record)?)
    } else {
        Vec::new()
    };
    let filing = alert(&record, &counts, &waits, at, waited);
    filing::file_if(conn, UPKEEP, &filing, now, |tx| {
        Ok(finished(tx)?.is_some_and(|(live, _)| live.pin == record.pin))
    })
}

/// The active train and its evidence counts, when the train has passed everything that every
/// platform it waits for listed, and failed nothing.
fn finished(conn: &Connection) -> Result<Option<(Record, Vec<Counts>)>> {
    let Some(record) = train::status(conn)?.active.filter(|record| {
        matches!(
            record.phase,
            Phase::Verifying | Phase::Repairing | Phase::Promoting
        )
    }) else {
        return Ok(None);
    };
    let Some(policy) = candidate_round::policy(conn)? else {
        return Ok(None);
    };
    let platforms = policy.train_verifiers();
    if platforms.is_empty() {
        return Ok(None);
    }
    let mut select = conn.prepare_cached(
        "SELECT json_extract(evidence_json, '$.listing_complete'),
                json_array_length(evidence_json, '$.required'),
                json_array_length(evidence_json, '$.passed'),
                json_array_length(evidence_json, '$.failed')
         FROM train_evidence WHERE train = ?1 AND generation = ?2 AND platform = ?3",
    )?;
    let mut counts = Vec::new();
    for os in platforms.keys() {
        let Some((complete, required, passed, failed)) = select
            .query_row(
                params![
                    i64::try_from(record.pin.train.0).unwrap_or(i64::MAX),
                    i64::try_from(record.pin.generation).unwrap_or(i64::MAX),
                    os.as_str()
                ],
                |row| {
                    Ok((
                        row.get::<_, Option<bool>>(0)?.unwrap_or(false),
                        count(row.get::<_, Option<i64>>(1)?),
                        count(row.get::<_, Option<i64>>(2)?),
                        count(row.get::<_, Option<i64>>(3)?),
                    ))
                },
            )
            .optional()?
        else {
            return Ok(None);
        };
        if required == 0 || failed > 0 || passed < required {
            return Ok(None);
        }
        counts.push(Counts {
            platform: os.as_str().to_owned(),
            listing_complete: complete,
            required,
            passed,
            failed,
        });
    }
    Ok(Some((record, counts)))
}

/// A stored count, where a missing or negative one means none.
fn count(value: Option<i64>) -> u64 {
    value.and_then(|n| u64::try_from(n).ok()).unwrap_or(0)
}

fn since(conn: &Connection) -> Result<Option<Since>> {
    let value: Option<String> = conn
        .query_row(
            "SELECT value FROM meta WHERE key = ?1",
            [SINCE_KEY],
            |row| row.get(0),
        )
        .optional()?;
    // An unreadable record starts the wait again rather than failing the pass.
    Ok(value.and_then(|text| serde_json::from_str(&text).ok()))
}

fn subject(train: u64, generation: u64) -> String {
    format!("{train}.{generation}")
}

/// One line for each thing the hub waits for before it promotes a verifying train.
fn waiting_for(holds: &Holds) -> Vec<String> {
    let mut lines = Vec::new();
    if let Some(copy) = &holds.copy {
        lines.push(format!(
            "The copy of repair {} (owner {}) to `staging`, which is still pending.",
            copy.source, copy.owner
        ));
    }
    for owed in &holds.adaptations {
        lines.push(format!(
            "Adaptation {} of train {}'s repair {}, which an earlier train still owes.",
            owed.ticket, owed.train.0, owed.source
        ));
    }
    if holds.revert {
        lines.push("A revert on `staging`, which is still pending.".into());
    }
    if let Some(push) = &holds.push {
        lines.push(format!(
            "An unfinished push of {} ({:?}), begun at {}.",
            push.intent.target, push.intent.operation, push.intended_at
        ));
    }
    lines
}

fn alert(
    record: &Record,
    counts: &[Counts],
    waits: &[String],
    at: Timestamp,
    waited: f64,
) -> Filing {
    let id = record.pin.train.0;
    let generation = record.pin.generation;
    let phase = serde_json::to_value(record.phase)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_default();
    let mut body = format!(
        "Release train {id} generation {generation} (head {}) has passed every check its \
         verifiers listed, with no failure, since {at}, {:.0} minutes ago. It has not shipped: \
         its phase is still `{phase}`. A finished train seals and promotes within minutes, \
         {}\n\nEvidence for this generation:\n",
        record.pin.head,
        waited / 60.0,
        if waits.is_empty() {
            "so something the hub does not report is holding it.".to_owned()
        } else {
            format!(
                "but the hub does not promote it while it waits for:\n- {}",
                waits.join("\n- ")
            )
        },
    );
    for platform in counts {
        let _ = writeln!(
            body,
            "- {}: {} checks required, {} passed, {} failed, listing {}.",
            platform.platform,
            platform.required,
            platform.passed,
            platform.failed,
            if platform.listing_complete {
                "complete"
            } else {
                "incomplete"
            },
        );
    }
    if let Some(reason) = &record.blocked {
        let _ = writeln!(body, "\nThe hub reported this blocker: {reason}");
    }
    body.push_str(
        "\nWhere to look:\n\
         - A listing that stays incomplete: the verifier waits for a check it cannot list. Compare \
         the train's required witnesses (the displaced catches in `candidate_receipts` and the \
         train repairs) with the family listings in the verifier's last train round, and read \
         that daemon's log for the round. A check that a later commit renamed or deleted can \
         never be listed.\n\
         - A complete listing in `verifying`: the hub has not moved the train to `promoting`. \
         Compare the evidence's policy hash and roster with the published policy.\n\
         - A pending `staging` copy: the train stays in `verifying` until the repair reaches \
         `staging` or becomes an adaptation. Run `ignite train show` and read the log of the \
         machine that holds the `staging` lease.\n\
         - `promoting` with complete evidence: the promote step refuses the seal. Read the tip \
         loop errors of the machine that holds the promote lease.\n\
         Record what held the train and fix its cause. This ticket closes by itself once the \
         train completes or moves to a new generation.",
    );
    Filing {
        signature: Signature::of_subject(&subject(id, generation), CATEGORY),
        evidence: record.pin.head.to_string(),
        fields: TicketFields {
            title: Some(format!(
                "Release train {id} passed every check but has not shipped"
            )),
            body: Some(body),
            priority: Some(0),
            ticket_type: Some(TicketType::Bug),
            labels: Some(vec![JUSTICIAR_LABEL.into(), "tier:high".into()]),
            ..TicketFields::default()
        },
        deps: Vec::new(),
        released: true,
        person: false,
        any_machine: false,
    }
}

/// Whether the train and generation a ticket names is still active and unshipped.
pub(super) fn verdict(conn: &Connection, ticket: &Ticket) -> Result<Verdict> {
    let Some(subject) = ticket
        .metadata
        .get(filing::FAULT_KEY)
        .and_then(|fault| fault.get("subject"))
        .and_then(|subject| subject.as_str())
    else {
        return Ok(Verdict::Unwatched);
    };
    let Some((train, generation)) = subject.split_once('.').and_then(|(train, generation)| {
        Some((train.parse::<u64>().ok()?, generation.parse::<u64>().ok()?))
    }) else {
        return Ok(Verdict::Unwatched);
    };
    let record = train::record(conn, TrainId(train))?;
    if record.is_some_and(|record| {
        record.phase != Phase::Complete && record.pin.generation == generation
    }) {
        return Ok(Verdict::Present);
    }
    Ok(Verdict::ConfirmedClear(format!(
        "release train {train} completed or moved past generation {generation}."
    )))
}

#[cfg(test)]
#[path = "train_finished_tests.rs"]
mod tests;
