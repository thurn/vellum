//! The one ticket for a `staging` whose build fails, filed from what landings saw.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::Connection;
use serde_json::Value;
use sha2::{Digest, Sha256};

use ignite_core::protocol::hub::BrokenBuildReport;
use ignite_core::protocol::tickets::{TicketFields, TicketType};
use ignite_core::time::Timestamp;
use ignite_store::Result;

use super::matches::open_holding_errors;
use super::{Filing, UPKEEP, file_or};
use crate::upkeep::clearing_kinds::BUILD_FAILED_CATEGORY;
use crate::upkeep::signature::Signature;

/// The metadata key of the compiler errors that a broken-build ticket was filed for.
pub(super) const ERRORS_KEY: &str = "ignite_broken_errors";

/// How many errors a ticket's body shows. Its metadata holds them all.
const SHOWN: usize = 20;

/// Files the P0 ticket for the build in `report`, or adds a line to the open ticket whose errors
/// include all of the report's, whichever check found them. Returns that ticket. It does not
/// revert anything: the tip round does, after it has found the culprit.
pub fn file_broken_build(
    conn: &mut Connection,
    report: &BrokenBuildReport,
    now: Timestamp,
) -> Result<String> {
    let BrokenBuildReport {
        ticket,
        check,
        commit,
        errors,
    } = report;
    let mut hasher = Sha256::new();
    for error in errors {
        hasher.update(error.len().to_le_bytes());
        hasher.update(error.as_bytes());
    }
    let signature = Signature {
        diagnostic: crate::upkeep::hex(&hasher.finalize()),
        ..Signature::of_subject("staging", BUILD_FAILED_CATEGORY)
    };
    let open = open_holding_errors(conn, errors)?.map(|open| open.id().to_owned());
    let body = if open.is_some() {
        format!("The landing of {ticket} found `{check}` failing to build at `{commit}` too.")
    } else {
        described(report)
    };
    let filing = Filing {
        signature,
        evidence: format!("{ticket}@{commit}"),
        fields: TicketFields {
            title: Some(format!("Build fails: {} at staging", check.family())),
            body: Some(body),
            ticket_type: Some(TicketType::Bug),
            priority: Some(0),
            labels: Some(vec!["tier:light".to_owned()]),
            metadata: Some(BTreeMap::from([(
                ERRORS_KEY.to_owned(),
                Value::from(errors.iter().cloned().collect::<Vec<_>>()),
            )])),
            ..TicketFields::default()
        },
        deps: Vec::new(),
        released: true,
        person: false,
        any_machine: true,
    };
    let filed = file_or(conn, UPKEEP, &filing, now, |conn| {
        open_holding_errors(conn, errors)
    })?;
    Ok(filed.ticket)
}

/// The body of a new ticket.
fn described(report: &BrokenBuildReport) -> String {
    let BrokenBuildReport {
        ticket,
        check,
        commit,
        errors,
    } = report;
    let shown: BTreeSet<&str> = errors.iter().take(SHOWN).map(String::as_str).collect();
    let mut shown = shown.into_iter().collect::<Vec<_>>().join("\n\n");
    if errors.len() > SHOWN {
        shown = format!("{shown}\n\nand {} more", errors.len() - SHOWN);
    }
    format!(
        "`staging` does not compile. The landing of {ticket} built `{check}` at commit \
         `{commit}`, and it failed there with these compiler errors. Each is its message, its \
         file and the source lines it shows.\n\n```\n{shown}\n```\n\nRepair it and land the \
         repair. If `staging` compiles again already, close this ticket."
    )
}

#[cfg(test)]
mod tests {
    use ignite_core::time::Timestamp;
    use ignite_store::hub::{self, tickets};

    use super::*;

    fn report(ticket: &str, check: &str, errors: &[&str]) -> BrokenBuildReport {
        BrokenBuildReport {
            ticket: ticket.parse().unwrap(),
            check: check.parse().unwrap(),
            commit: "a".repeat(40).parse().unwrap(),
            errors: errors.iter().map(|error| (*error).to_owned()).collect(),
        }
    }

    #[test]
    fn one_ticket_holds_the_errors_of_a_broken_staging() {
        let now: Timestamp = "2026-12-30T16:12:00Z".parse().unwrap();
        let mut conn = hub::open_in_memory().unwrap();
        let both = ["error: one is missing", "error: two is missing"];
        let first = report("t.1", "lint:lib", &both);
        let filed = file_broken_build(&mut conn, &first, now).unwrap();

        let ticket = tickets::load(&conn, &filed).unwrap().unwrap();
        assert_eq!(ticket.priority, 0);
        assert!(ticket.labels.iter().any(|label| label == "tier:light"));
        assert!(
            ticket.body.contains("error: two is missing"),
            "{}",
            ticket.body
        );
        assert!(ticket.body.contains(&"a".repeat(40)));
        assert_eq!(ticket.defer_until, None);

        for later in [
            report("t.2", "lint:lib", &both),
            report("t.3", "unit:a", &both[1..]),
        ] {
            assert_eq!(file_broken_build(&mut conn, &later, now).unwrap(), filed);
        }
        let other = report("t.4", "lint:lib", &["error: three is missing"]);
        assert_ne!(file_broken_build(&mut conn, &other, now).unwrap(), filed);
    }
}
