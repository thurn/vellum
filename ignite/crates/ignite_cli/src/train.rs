//! `ignite train` shows the release train and applies the operator remedies for a train that
//! cannot make progress by itself, in place of hand edits to the hub's database. Each request
//! is an authenticated write to the hub's train route, which records the machine and the
//! reason in the train's journal.

use std::fmt::Write as _;

use clap::Subcommand;

use ignite_core::config::Os;
use ignite_core::ids::Commit;
use ignite_core::protocol::client::{Exit, Reply};
use ignite_core::shutdown::local_text;
use ignite_core::time::{Timestamp, pacific_offset_minutes};
use ignite_core::tipround::shared::train::{
    Action, Effect, EvidenceCount, JoinStepEntry, Operation, Phase, Pin, Remedy, RemedyEntry,
    Request, Response, VERSION,
};
use ignite_core::tipround::shared::{self, Command};

use crate::client::session_from_env;
use crate::ticket::Hub;
use crate::ticket::http::{Failure, Result, usage};

#[derive(Debug, Subcommand)]
pub enum TrainCommand {
    /// Print the train record, each platform's evidence counts and the train's journal.
    Show,
    /// Ask one platform's verifier to list the train's head again on its next round. Its
    /// obligations are replaced and its verdicts for checks still required are kept.
    Relist {
        /// The platform: macos, linux or windows.
        platform: String,
        /// Why, recorded in the train's journal.
        #[arg(long)]
        reason: String,
    },
    /// Start a new generation on the same head, so every platform's evidence restarts.
    /// Passes already stored for the same inputs come back from the results cache.
    Recut {
        /// Why, recorded in the train's journal.
        #[arg(long)]
        reason: String,
    },
    /// Name another ticket's fix for a deferred landing during verification, or for a
    /// closed staging adaptation that a train waits for.
    Nominate {
        /// The deferred landing or the train repair awaiting adaptation.
        source: String,
        /// The receipt of the staging landing that fixed it.
        receipt: String,
        /// The deferred landing owner or the closed adaptation ticket.
        #[arg(long)]
        owner: String,
        /// Why the receipt fixes the failure, recorded in the train's journal.
        #[arg(long)]
        reason: String,
    },
}

pub fn run(command: &TrainCommand) -> Reply {
    let env = |name: &str| std::env::var(name).ok();
    let actor = session_from_env(env).map_or_else(|| "ignite".to_owned(), |s| s.to_string());
    let cwd = std::env::current_dir().unwrap_or_default();
    Hub::load(&cwd, actor, env)
        .and_then(|hub| execute(&hub, command))
        .unwrap_or_else(Failure::into_reply)
}

pub fn execute(hub: &Hub, command: &TrainCommand) -> Result<Reply> {
    let remedy = match command {
        TrainCommand::Show => {
            let (value, shown) = send(hub, Action::Show)?;
            return Ok(answer(value, render(&shown)));
        }
        TrainCommand::Relist { platform, reason } => (Remedy::Relist(os(platform)?), reason),
        TrainCommand::Recut { reason } => (Remedy::Recut, reason),
        TrainCommand::Nominate {
            source,
            receipt,
            owner,
            reason,
        } => {
            let commit = |text: &str| {
                text.parse::<Commit>()
                    .map_err(|_| usage(format!("{text} is not a commit")))
            };
            let remedy = Remedy::Nominate {
                source: commit(source)?,
                receipt: commit(receipt)?,
                owner: owner
                    .parse()
                    .map_err(|_| usage(format!("{owner} is not a ticket")))?,
            };
            (remedy, reason)
        }
    };
    let (remedy, reason) = remedy;
    if reason.trim().is_empty() {
        return Err(usage("give the reason with --reason"));
    }
    let (_, shown) = send(hub, Action::Show)?;
    let record = shown
        .status
        .active
        .ok_or_else(|| Failure::new(Exit::Conflict, "no release train is active"))?;
    let pin = record.pin.clone();
    let (value, after) = send(
        hub,
        Action::Remedy {
            pin: pin.clone(),
            remedy: remedy.clone(),
            reason: reason.clone(),
        },
    )?;
    let text = match remedy {
        // The hub refuses this entry as a request, and no command sends it.
        Remedy::Rechecked { source, .. } => format!("Rechecked {source}."),
        Remedy::Relist(platform) => format!(
            "Asked the {platform} verifier to list release train {} (generation {}) again on its \
             next round. Its verdicts for checks still required are kept.",
            pin.train.0, pin.generation
        ),
        Remedy::Recut => format!(
            "Recut release train {} on {} as generation {}. Every platform's evidence restarts.",
            pin.train.0,
            pin.head,
            after
                .status
                .active
                .map_or(pin.generation + 1, |record| record.pin.generation)
        ),
        Remedy::Nominate { receipt, owner, .. } if record.phase == Phase::Reconciling => format!(
            "Nominated {receipt} for adaptation {owner}. Release train {} will wait for the \
             verifier to confirm the receipt in staging history.",
            pin.train.0
        ),
        Remedy::Nominate { receipt, owner, .. }
            if record
                .owed
                .iter()
                .any(|owed| owed.ticket == owner && owed.is_open()) =>
        {
            format!(
                "Nominated {receipt} for adaptation {owner}, which release train {} owes. A \
                 verifier will apply that landing to the train.",
                pin.train.0
            )
        }
        Remedy::Nominate {
            source, receipt, ..
        } => {
            let (_, now) = send(hub, Action::Show)?;
            replaced(&pin, &source, &receipt, &shown.remedies, &now.remedies)
        }
    };
    Ok(answer(value, text))
}

/// What a nomination for a deferred landing did: the landing it named, and each one that the
/// hub journaled with it because the same revert undid it for the same failure.
fn replaced(
    pin: &Pin,
    source: &Commit,
    receipt: &Commit,
    before: &[RemedyEntry],
    after: &[RemedyEntry],
) -> String {
    let mut text = format!(
        "Nominated {receipt} as the replacement for {source} in release train {}. The \
         exclusion lifts once every canonical verifier passes the original failing checks.",
        pin.train.0
    );
    for entry in after.iter().filter(|entry| !before.contains(entry)) {
        if let Remedy::Nominate {
            source: other,
            receipt: fix,
            owner,
        } = &entry.remedy
            && fix == receipt
            && other != source
        {
            let _ = write!(
                text,
                "\nThe same nomination covers {other}, owned by {owner}, which the same revert \
                 undid for the same failure."
            );
        }
    }
    text
}

fn os(name: &str) -> Result<Os> {
    [Os::Macos, Os::Linux, Os::Windows]
        .into_iter()
        .find(|os| os.as_str() == name)
        .ok_or_else(|| {
            usage(format!(
                "unknown platform {name}: use macos, linux or windows"
            ))
        })
}

fn send(hub: &Hub, action: Action) -> Result<(serde_json::Value, Response)> {
    let command = Command::Train(Box::new(Request {
        version: VERSION,
        action,
    }));
    let body = serde_json::to_value(command).map_err(usage)?;
    let value = hub.post(&["tips", "shared"], &body, false)?.json()?;
    let reply: shared::Reply = serde_json::from_value(value.clone()).map_err(usage)?;
    let response = reply
        .train
        .ok_or_else(|| usage("the hub answered without a train"))?;
    Ok((value, *response))
}

fn answer(value: serde_json::Value, text: String) -> Reply {
    Reply {
        exit: Exit::Success,
        text,
        handle: None,
        json: Some(value),
    }
}

/// `ignite fleet`'s train block, then the rest of the record, each platform's evidence counts
/// and the journal of Git effects, operator remedies, new generations and join steps, oldest
/// first.
pub fn render(shown: &Response) -> String {
    let mut text = String::new();
    let Some(report) = &shown.report else {
        return "Release trains are not configured.\n".into();
    };
    for line in report.lines() {
        let _ = writeln!(text, "{line}");
    }
    let Some(record) = &report.latest else {
        return text;
    };
    let _ = write!(
        text,
        "  Expected master {}. Started {}. Escalates {}.",
        record.expected_master,
        pacific(record.started_at),
        pacific(record.escalate_at)
    );
    if let Some(at) = record.first_failure_at {
        let _ = write!(text, " First failure {}.", pacific(at));
    }
    if let Some(at) = record.defer_at {
        let _ = write!(text, " Defers {}.", pacific(at));
    }
    if let Some(build) = &record.broken_build {
        let _ = write!(text, " Broken build {}.", build.check);
    }
    text.push('\n');
    for evidence in &shown.evidence_counts {
        let _ = writeln!(text, "  {}", counts(evidence));
    }
    let mut journal: Vec<(Timestamp, String)> = shown
        .journal
        .iter()
        .map(|effect| (effect.intended_at, effect_line(effect)))
        .chain(
            shown
                .remedies
                .iter()
                .map(|entry| (entry.at, remedy_line(entry))),
        )
        .chain(shown.generations.iter().map(|entry| {
            (
                entry.at,
                format!("Generation {}: {}.", entry.pin.generation, entry.cause),
            )
        }))
        .chain(
            shown
                .join_steps
                .iter()
                .map(|entry| (entry.at, step_line(entry))),
        )
        .collect();
    journal.sort_by_key(|(at, _)| *at);
    if !journal.is_empty() {
        let _ = writeln!(text, "Journal:");
    }
    for (at, line) in journal {
        let _ = writeln!(text, "  {} {line}", pacific(at));
    }
    text
}

fn counts(evidence: &EvidenceCount) -> String {
    let listing = if evidence.listing_complete {
        "listing complete"
    } else {
        "listing incomplete"
    };
    let without = evidence
        .required
        .saturating_sub(evidence.passed + evidence.failed.len());
    format!(
        "{} evidence (generation {}): {listing}, {} required, {} passed, {} failed, {without} \
         without a verdict.",
        evidence.platform,
        evidence.pin.generation,
        evidence.required,
        evidence.passed,
        evidence.failed.len()
    )
}

fn effect_line(effect: &Effect) -> String {
    let intent = &effect.intent;
    let from = intent
        .expected_ref
        .as_ref()
        .map_or_else(|| "nothing".to_owned(), ToString::to_string);
    let mut line = format!(
        "{} (generation {}) by {}: {from} to {}.",
        operation(&intent.operation),
        intent.lease.pin.generation,
        intent.lease.writer,
        intent.target
    );
    match (&effect.observed, effect.finalized_at) {
        (_, Some(at)) => {
            let _ = write!(line, " Finished {}.", pacific(at));
        }
        (Some(seen), None) => {
            let remote = seen
                .remote
                .as_ref()
                .map_or_else(|| "no ref".to_owned(), ToString::to_string);
            let _ = write!(line, " Observed {remote} {}.", pacific(seen.at));
        }
        (None, None) => line.push_str(" Not yet observed."),
    }
    line
}

fn step_line(entry: &JoinStepEntry) -> String {
    let took = entry.ended_at.map_or_else(
        || "Not finished.".to_owned(),
        |end| {
            let seconds = end.seconds_since(entry.at).max(0.0);
            format!("Took {:.1} min.", seconds / 60.0)
        },
    );
    format!("Join with staging: {}. {took}", entry.step)
}

fn remedy_line(entry: &RemedyEntry) -> String {
    let what = match &entry.remedy {
        Remedy::Relist(platform) => format!("Relist {platform}"),
        Remedy::Recut => "Recut".to_owned(),
        Remedy::Nominate {
            source,
            receipt,
            owner,
        } => format!("Nominate {receipt} for {source} owned by {owner}"),
        Remedy::Rechecked { source, passed } => {
            let checks: Vec<_> = passed.iter().map(|key| key.check.as_str()).collect();
            format!("Keep {source}, which passes {}", checks.join(", "))
        }
    };
    format!(
        "{what} (generation {}) by {}: {}",
        entry.pin.generation, entry.machine, entry.reason
    )
}

fn operation(operation: &Operation) -> String {
    match operation {
        Operation::Cut => "Cut".into(),
        Operation::Verify(os) => format!("Verify {os}"),
        Operation::Recheck(os) => format!("Recheck {os}"),
        Operation::Attribute(os) => format!("Attribute {os}"),
        Operation::Repair(commit) => format!("Repair {commit}"),
        Operation::Propagate(commit) => format!("Propagate {commit}"),
        Operation::RevertTrain(commit) => format!("Revert {commit} on the train"),
        Operation::RevertStaging(commit) => format!("Revert {commit} on staging"),
        Operation::Exclude(commit) => format!("Exclude {commit}"),
        Operation::Promote => "Promote".into(),
        Operation::Reconcile => "Reconcile".into(),
    }
}

fn pacific(time: Timestamp) -> String {
    format!("{} Pacific", local_text(time, pacific_offset_minutes(time)))
}

#[cfg(test)]
#[path = "train_tests.rs"]
mod tests;
