//! A ticket for each check family that has gone more than a day without a verdict at `master`.
//!
//! With a release train, every listed check should have a verdict at some `master` at least once
//! every [`VERDICT_BOUND_HOURS`]. A train verifies only part of its listing and defers the rest
//! to the sweep at the shipped `master` (`[train] sweep_deferred`). On December 17 that sweep
//! ran no check at all for two days, because the hub refused every batch claim it made, and
//! nothing said so: `ignite train show` printed the `script` family's oldest verdict at 54.9
//! hours, but no ticket owned it, so no worker looked.
//!
//! [`file`] reads the hourly measurement (`ignite_store::hub::verdict_ages`) and files one
//! ticket per family whose oldest verdict passes the bound, naming the check, its age and how
//! many of the family's checks have a result. The ticket clears once the family's oldest verdict
//! is within the bound again, or the shipped train no longer lists the family.
//!
//! The evidence is only that the family is overdue, so the hourly measurement adds nothing to an
//! open ticket. A ticket that a landing closed stays closed for [`GRACE_SECONDS`], and reopens if
//! the family is still overdue then. Until December 30, 2026 the evidence was the oldest check
//! and the time of its verdict. Many checks share that time, and the measurement could name
//! another of them an hour later, so it looked like a new fault. That day the `client-autoplay`
//! ticket reopened 7 minutes after its fix landed, before any sweep had run with the fix, and the
//! `client-test` ticket reopened twice. Each time another worker investigated the same wait.

use rusqlite::Connection;

use ignite_core::protocol::tickets::{TicketFields, TicketType};
use ignite_core::shutdown::local_text;
use ignite_core::time::{Timestamp, pacific_offset_minutes};
use ignite_core::tipround::shared::train::{FamilyVerdictAge, VERDICT_BOUND_HOURS, VerdictAges};
use ignite_store::Result;
use ignite_store::hub::{candidate_round, verdict_ages};

use super::clearing_kinds::Verdict;
use super::filing::{self, Filed, Filing, UPKEEP};
use super::signature::Signature;

/// The signature category. The subject is the family.
pub(super) const CATEGORY: &str = "verdict-bound";

/// The evidence of a family past the bound, the same for as long as the fault lasts.
const EVIDENCE: &str = "overdue";

/// How long a ticket closed by a worker stays closed while its family is still overdue. The fix
/// must be released to the verifiers, and a train of several hours can come before the next
/// sweep, which then still has to build and run the family.
const GRACE_SECONDS: f64 = 8.0 * 3600.0;

fn pacific(time: Timestamp) -> String {
    format!("{} Pacific", local_text(time, pacific_offset_minutes(time)))
}

fn hours(ages: &VerdictAges, age: &FamilyVerdictAge) -> f64 {
    ages.measured_at.seconds_since(age.newest) / 3600.0
}

/// The families of the last measurement whose oldest verdict passes the bound.
fn late(ages: &VerdictAges) -> impl Iterator<Item = &FamilyVerdictAge> {
    ages.families
        .iter()
        .filter(|age| hours(ages, age) > VERDICT_BOUND_HOURS)
}

/// Files or updates one ticket per family past [`VERDICT_BOUND_HOURS`]. Nothing is filed
/// without a release train, whose listing the measurement reads.
pub(super) fn file(conn: &mut Connection, now: Timestamp) -> Result<Vec<Filed>> {
    if !candidate_round::train_enabled(conn)? {
        return Ok(Vec::new());
    }
    let Some(ages) = verdict_ages::stored(conn)? else {
        return Ok(Vec::new());
    };
    let mut filed = Vec::new();
    for age in late(&ages) {
        let signature = Signature::of_subject(&age.family, CATEGORY);
        let key = signature.key();
        if let Some(evidence) =
            filing::lasting_evidence(conn, &key, EVIDENCE, GRACE_SECONDS, now)?
        {
            let filing = alert(&ages, age, signature, evidence);
            filed.push(filing::file(conn, UPKEEP, &filing, now)?);
        }
    }
    Ok(filed)
}

fn alert(
    ages: &VerdictAges,
    age: &FamilyVerdictAge,
    signature: Signature,
    evidence: String,
) -> Filing {
    let family = &age.family;
    let body = format!(
        "The `{family}` family has gone {:.1} hours without a verdict at `master`, past the \
         {VERDICT_BOUND_HOURS:.0}-hour bound. Its oldest check, `{}`, has waited since {} \
         (measured at {}); {} of the family's listed checks have a cached result.\n\n\
         The newest promoted train listed these checks and deferred them, so only the sweep of \
         deferred checks at the shipped `master` runs them (\"Deferred checks after promotion\" \
         in `docs/ignite.md`). Find why it has not reached them:\n\
         - Read the tip rounds at `master` in the daemon logs of the canonical host and the \
         `[train] helpers`: a sweep prints \"running the N checks without a verdict there\", \
         then each batch it could not claim and why.\n\
         - Check how long trains leave the canonical host free (`ignite train show`) and whether \
         the helpers take sweep batches while it verifies.\n\
         - Check whether the family's machines (`families` in `ignite.toml`) are up.\n\
         Fix the cause so the family runs at least once a day. This ticket closes by itself once \
         the family's oldest verdict is within the bound.",
        hours(ages, age),
        age.check,
        pacific(age.newest),
        pacific(ages.measured_at),
        age.checks,
    );
    Filing {
        signature,
        evidence,
        fields: TicketFields {
            title: Some(format!(
                "`{family}` has no verdict at master for over {VERDICT_BOUND_HOURS:.0} hours"
            )),
            body: Some(body),
            priority: Some(1),
            ticket_type: Some(TicketType::Bug),
            labels: Some(vec!["needs:fleet".into(), "tier:high".into()]),
            ..TicketFields::default()
        },
        deps: Vec::new(),
        released: true,
        person: false,
        any_machine: true,
    }
}

/// Whether `family` is still past the bound in the last measurement.
pub(super) fn verdict(conn: &Connection, family: &str) -> Result<Verdict> {
    let Some(ages) = verdict_ages::stored(conn)? else {
        return Ok(Verdict::Unwatched);
    };
    if late(&ages).any(|age| age.family == family) {
        return Ok(Verdict::Present);
    }
    Ok(Verdict::Cleared(format!(
        "every listed `{family}` check had a verdict at `master` within {VERDICT_BOUND_HOURS:.0} \
         hours when upkeep measured at {}.",
        pacific(ages.measured_at)
    )))
}

#[cfg(test)]
#[path = "verdict_bound_tests.rs"]
mod tests;
