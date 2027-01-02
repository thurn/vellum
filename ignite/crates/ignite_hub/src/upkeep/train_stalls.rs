//! A release train ships only once every canonical verifier has reported a verdict for each of
//! its checks. Release train 1 gained no Linux verdicts for 50 minutes: every round on the Linux
//! verifier ended in the same error and ran no checks. Nothing filed a ticket, because the only
//! train alert came six hours after the cut (`escalate_at`), later than the release boundary the
//! train was meant to meet.
//!
//! A platform is stalled when the train is verifying and the platform still owes verdicts (its
//! listing is incomplete or some required check has no verdict), and one of these holds:
//!
//! - Its round is under way and posting parts of its verdicts (see
//!   [`ignite_core::tipround::shared::train::partial`]), and it has posted nothing for
//!   [`STALL_SECONDS`].
//! - Its verdict count last grew more than [`STALL_SECONDS`] ago, and a round started and ended
//!   since then, while no round is posting.
//! - Its verdict count last grew more than [`HUNG_SECONDS`] ago, whatever its rounds did.
//!
//! A platform that has gained no verdict in this generation counts from the start of the
//! generation: the cut for the first one.
//!
//! A round posts the verdicts it has, or only that it is alive, every five minutes while it runs,
//! and the hub records when each platform last posted. A round is under way when its last post
//! came after the last round the platform reported had ended. The first macOS round of release
//! train 7 ran from 1:28 to 2:42 PM Pacific on December 17 and reported its 80,653 verdicts only
//! at its end. An earlier round of the generation had ended without a verdict, so upkeep filed a
//! stall ticket 72 minutes after the cut for a platform that was working. Its posts now count as
//! progress. A round that stops posting for [`STALL_SECONDS`] has hung or died, and is a stall
//! even though it never reported an end.
//!
//! A daemon from before rounds posted parts reports only when a round ends, and the first round
//! after a cut builds and runs everything. First rounds on the macOS verifier took 27 to 98
//! minutes on Dec 15 and 16, so for a platform that has not posted since its last round ended,
//! only a round that ended without storing a verdict counts as a stall before [`HUNG_SECONDS`].
//!
//! Only the canonical hosts of the train's roster can stall it. A `[train] helpers` machine is
//! not a platform: its portable verdicts reach the train through the evidence of the canonical
//! host that owns the family, and a batch it leases goes back to the queue ten minutes after it
//! stops renewing, so an offline helper delays the owner by at most that and is never alerted on.
//!
//! Upkeep files one P0 ticket per train, generation and platform, quoting the last round's error,
//! and [`super::clearing`] closes it once the platform gains a verdict, the train starts a new
//! generation or the train stops verifying.
//!
//! A stall that another ticket already owns gets no second ticket. While a freeze's recovery
//! ticket covers the lag, nothing is filed. While the train's own alert is open (a missed cut or
//! the six-hour escalation, filed by `master_lag.rs`), the stall is added to that ticket as a
//! comment.

use std::fmt::Write as _;

use ignite_core::config::Os;
use ignite_core::protocol::tickets::{JUSTICIAR_LABEL, TicketFields, TicketType};
use ignite_core::shutdown::local_text;
use ignite_core::time::{Timestamp, pacific_offset_minutes};
use ignite_core::tipround::shared::train::{
    ExclusionConflict, MissingEvidence, Phase, Pin, PlatformProgress, TrainId,
};
use ignite_store::Result;
use ignite_store::hub::{candidate_round, train};
use rusqlite::Connection;

use super::clearing_kinds::Verdict;
use super::filing::{self, Filed, Filing, UPKEEP};
use super::master_lag::trains;
use super::signature::Signature;

/// The fault category of a stall ticket. Its subject is `<train>/<generation>`, and its platform
/// is the stalled platform.
pub(crate) const CATEGORY: &str = "release-train-verdict-stall";

/// How long a round under way may go without posting, and how long a platform that owes verdicts
/// may go without gaining one once a round that started after the last gain has ended: 30
/// minutes. A round posts every five minutes, so this allows five missed posts. A round on a
/// loaded verifier takes about eight minutes once the train's products are built, so this also
/// allows three rounds that store nothing.
pub const STALL_SECONDS: f64 = 30.0 * 60.0;

/// How long a platform that owes verdicts may go without gaining one when neither rule of
/// [`STALL_SECONDS`] applies: two hours. A round that keeps posting while it builds its products,
/// or a daemon that reports only at the end of a round, gains nothing until the build is done.
/// The longest first round seen on a verifier took 98 minutes, and a round that never gains a
/// verdict would otherwise wait for the train's six-hour escalation.
pub const HUNG_SECONDS: f64 = 2.0 * 3600.0;

/// One platform that has gained no verdict for [`STALL_SECONDS`] or [`HUNG_SECONDS`].
pub(super) struct Stall {
    pin: Pin,
    platform: Os,
    /// When the platform last gained a verdict, or when the generation began if it never has.
    since: Timestamp,
    progress: Option<PlatformProgress>,
    missing: MissingEvidence,
    /// The exclusion that conflicted at the train's head, which holds the train.
    conflict: Option<ExclusionConflict>,
}

impl Stall {
    fn signature(&self) -> Signature {
        signature(self.pin.train, self.pin.generation, self.platform.as_str())
    }
}

fn signature(train: TrainId, generation: u64, platform: &str) -> Signature {
    Signature {
        subject: format!("{}/{generation}", train.0),
        category: CATEGORY.to_owned(),
        platform: platform.to_owned(),
        diagnostic: String::new(),
    }
}

fn pacific(at: Timestamp) -> String {
    format!("{} Pacific", local_text(at, pacific_offset_minutes(at)))
}

/// Every stalled platform of the active train.
pub(super) fn stalls(conn: &Connection, now: Timestamp) -> Result<Vec<Stall>> {
    let Some(record) = train::status(conn)?
        .active
        .filter(|record| record.phase == Phase::Verifying)
    else {
        return Ok(Vec::new());
    };
    let policy = candidate_round::policy(conn)?;
    let Some(report) = train::report(conn, policy.as_ref(), now)? else {
        return Ok(Vec::new());
    };
    if report.latest.as_ref().map(|latest| &latest.pin) != Some(&record.pin) {
        return Ok(Vec::new());
    }
    let began = train::generation_since(conn, &record, now)?;
    let evidence = train::evidence(conn, &record.pin)?;
    let mut stalls = Vec::new();
    for missing in report.missing_evidence {
        if !missing.listing_incomplete && missing.without_verdict == 0 {
            continue;
        }
        // A platform whose evidence is already answered (every required check answered and any
        // missing listing recorded in `failed_listings`) can produce no more verdicts on this
        // generation; it waits for a train repair, not a verifier fix.
        if evidence
            .iter()
            .any(|e| e.platform == missing.platform && train::settled::answered(e))
        {
            continue;
        }
        let progress = report
            .progress
            .iter()
            .find(|progress| progress.platform == missing.platform)
            .cloned();
        let since = progress
            .as_ref()
            .and_then(|progress| progress.verdicts_at)
            .unwrap_or(began);
        let last_round = progress
            .as_ref()
            .and_then(|progress| progress.last_round.as_ref());
        // A round is under way, and posting, when the platform posted after its last round ended.
        let posting = progress
            .as_ref()
            .and_then(|progress| progress.posted_at)
            .filter(|posted| last_round.is_none_or(|round| *posted > round.ended_at));
        // A round that started after the last verdict gain and has ended stored nothing. Its
        // `verdicts` count can't say so: the hub replaces it with the platform's total when the
        // round ended in an error.
        let barren = last_round.is_some_and(|round| round.started_at >= since);
        let stalled = match posting {
            Some(posted) => {
                now.seconds_since(posted.max(since)) > STALL_SECONDS
                    || now.seconds_since(since) > HUNG_SECONDS
            }
            None if barren => now.seconds_since(since) > STALL_SECONDS,
            None => now.seconds_since(since) > HUNG_SECONDS,
        };
        if stalled {
            stalls.push(Stall {
                pin: record.pin.clone(),
                platform: missing.platform,
                since,
                progress,
                missing,
                conflict: record
                    .exclusion_conflict
                    .clone()
                    .filter(|conflict| conflict.head == record.pin.head),
            });
        }
    }
    Ok(stalls)
}

/// Files or updates a ticket for each stalled platform, or adds the stall to the train's own
/// alert when that is open.
pub(super) fn file(conn: &mut Connection, now: Timestamp) -> Result<Vec<Filed>> {
    // Retire a train held on an exclusion conflict once its deferred landing's replacement has
    // landed on staging outside the cut, so verifiers stop warming the old cut and cut a new one.
    let retired = {
        let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let retired = train::restoration::retire_held_if_replaced(&tx, now)?;
        if retired {
            tx.commit()?;
        }
        retired
    };
    if retired {
        return Ok(Vec::new());
    }
    let stalls = stalls(conn, now)?;
    if stalls.is_empty() || super::freeze::covers_master_lag(conn, now)? {
        return Ok(Vec::new());
    }
    let mut filed = Vec::new();
    for stall in stalls {
        let owner = trains::signature(stall.pin.train).key();
        let pin = stall.pin.clone();
        filed.extend(filing::file_if_or(
            conn,
            UPKEEP,
            &filing_for(&stall, now),
            now,
            |conn| filing::open_match(conn, &owner),
            |tx| {
                Ok(train::status(tx)?
                    .active
                    .is_some_and(|record| record.pin == pin && record.phase == Phase::Verifying)
                    && !super::freeze::covers_master_lag(tx, now)?)
            },
        )?);
    }
    Ok(filed)
}

/// What the last round on the platform reported, and when a round last posted, if one has.
fn last_round(stall: &Stall) -> String {
    let posted = stall
        .progress
        .as_ref()
        .and_then(|progress| progress.posted_at)
        .map(|at| {
            format!(
                "\n\nA round on this platform last posted the verdicts it had, or that it was \
                 still running, at {}.",
                pacific(at)
            )
        });
    let mut text = round_text(stall);
    text.push_str(posted.as_deref().unwrap_or_default());
    text
}

fn round_text(stall: &Stall) -> String {
    let Some(round) = stall
        .progress
        .as_ref()
        .and_then(|progress| progress.last_round.as_ref())
    else {
        return "No round on this platform has reported to the hub.".to_owned();
    };
    let ended = pacific(round.ended_at);
    match &round.error {
        Some(error) => format!(
            "The last round ended at {ended} with this error, after running {} checks and \
             finding {} cached:\n\n> {error}",
            round.ran, round.cached
        ),
        None => format!(
            "The last round ended at {ended} without an error, after running {} checks and \
             finding {} cached, and stored no new verdict.",
            round.ran, round.cached
        ),
    }
}

fn filing_for(stall: &Stall, now: Timestamp) -> Filing {
    let id = stall.pin.train.0;
    let platform = stall.platform.as_str();
    let generation = stall.pin.generation;
    let since = pacific(stall.since);
    let minutes = now.seconds_since(stall.since) / 60.0;
    let error = stall
        .progress
        .as_ref()
        .and_then(|progress| progress.last_round.as_ref())
        .map_or("no round reported", |round| {
            round.error.as_deref().unwrap_or("ok")
        });
    let mut owed = format!(
        "{} required checks have no verdict",
        stall.missing.without_verdict
    );
    if stall.missing.listing_incomplete {
        owed.push_str(", and the platform's listing of required checks is incomplete");
    }
    let mut body = format!(
        "Release train {id} has gained no {platform} verdicts since {since}, {minutes:.0} \
         minutes before upkeep filed this ticket. The train is verifying generation \
         {generation} at `{}`, and on {platform} {owed}. The train cannot ship until every \
         platform has a verdict for each of its checks.\n\n{}\n\n",
        stall.pin.head,
        last_round(stall),
    );
    body.push_str(&match &stall.conflict {
        Some(conflict) => conflict_instructions(conflict),
        None => log_instructions(platform, &since),
    });
    let _ = write!(
        body,
        " Upkeep closes this ticket when {platform} gains a verdict again, or when the train \
         starts a new generation or stops verifying."
    );
    let conflict = stall.conflict.as_ref().map_or_else(String::new, |c| {
        format!("\nThe exclusion of {} conflicts", c.source)
    });
    Filing {
        signature: stall.signature(),
        // Stable across passes: a new error, a new conflict, or a new stall after verdicts
        // grew, is news.
        evidence: format!(
            "{platform} generation {generation}: no verdict since {since}\nLast round: \
             {error}{conflict}"
        ),
        fields: TicketFields {
            title: Some(format!(
                "Release train {id} stopped gaining {platform} verdicts"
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

fn log_instructions(platform: &str, since: &str) -> String {
    format!(
        "`ignite fleet` shows each platform's last round and its rate of new verdicts. Read the \
         canonical {platform} verifier's daemon log for the rounds since {since}, find why they \
         store no verdict, and fix it."
    )
}

/// The train is held by an exclusion that conflicted, so the verifiers' logs hold nothing.
fn conflict_instructions(conflict: &ExclusionConflict) -> String {
    let ExclusionConflict {
        source,
        head,
        owner,
        reason,
        recheck,
    } = conflict;
    if let Some(recheck) = recheck {
        let platforms: Vec<_> = recheck.waiting.keys().map(|os| os.as_str()).collect();
        return format!(
            "Excluding the deferred landing {source} conflicts with later work at {head}, so its \
             original failing checks run again there first. The train waits for them on {}. If \
             that verifier is not running them, read its daemon log. The hub holds the train for \
             {owner} when the checks do not all pass.",
            platforms.join(", ")
        );
    }
    format!(
        "The train is held because excluding the deferred landing {source} conflicts with later \
         work at {head}:\n\n> {reason}\n\n{owner} owns its repair, and its comments list the \
         possible fixes. Either land the fix under {owner}, or, once you confirm that a landing \
         in this cut already fixed the failure, run `ignite train nominate {source} <receipt> \
         --owner {owner} --reason \"<why it fixes it>\"`."
    )
}

/// Whether the stall a ticket reports still holds: the same train, generation and platform is
/// still stalled. Anything else ends it at once, so the ticket closes without the usual hour.
pub(super) fn verdict(
    conn: &Connection,
    subject: &str,
    platform: &str,
    now: Timestamp,
) -> Result<Verdict> {
    let Some((id, generation)) = subject
        .split_once('/')
        .and_then(|(id, generation)| Some((id.parse().ok()?, generation.parse::<u64>().ok()?)))
    else {
        return Ok(Verdict::Unwatched);
    };
    let train = TrainId(id);
    if stalls(conn, now)?.iter().any(|stall| {
        stall.pin.train == train
            && stall.pin.generation == generation
            && stall.platform.as_str() == platform
    }) {
        return Ok(Verdict::Present);
    }
    let reason = match train::record(conn, train)? {
        Some(record) if record.pin.generation != generation => format!(
            "release train {id} moved on to generation {}.",
            record.pin.generation
        ),
        Some(record) if record.phase == Phase::Verifying => {
            format!(
                "{platform} gained a verdict, owes none, has a round under way that posted \
                 recently, or has no round in generation {generation} that ended without storing \
                 one."
            )
        }
        _ => format!("release train {id} is no longer verifying."),
    };
    Ok(Verdict::ConfirmedClear(reason))
}

#[cfg(test)]
#[path = "train_stalls_tests.rs"]
mod tests;
