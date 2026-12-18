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
//! many of the family's checks have a result. The evidence is the check and the time of its
//! verdict, so the hourly measurement adds nothing to an open ticket until the oldest check
//! changes. The ticket clears once the family's oldest verdict is within the bound again, or
//! the shipped train no longer lists the family.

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
    let filings: Vec<Filing> = late(&ages).map(|age| alert(&ages, age)).collect();
    filings
        .iter()
        .map(|filing| filing::file(conn, UPKEEP, filing, now))
        .collect()
}

fn alert(ages: &VerdictAges, age: &FamilyVerdictAge) -> Filing {
    let family = &age.family;
    let body = format!(
        "The `{family}` family has gone {:.1} hours without a verdict at `master`, past the \
         {VERDICT_BOUND_HOURS:.0}-hour bound. Its oldest check is `{}`, last verdict at {} \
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
        signature: Signature::of_subject(family, CATEGORY),
        evidence: format!("{}@{}", age.check, age.newest),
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
