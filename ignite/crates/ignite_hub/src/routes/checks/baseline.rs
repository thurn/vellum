//! A cloud landing's report can request a fleet run. Only a fleet result bound to the exact
//! staging commit and result key can allow a retry to leave the check out of the gate.

use std::collections::BTreeMap;

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::json;

use ignite_core::config::Os;
use ignite_core::ids::{Commit, InputHash, TicketId};
use ignite_core::protocol::hub::{
    BaselineFailure, BaselineResolution, FoundBy, LandingRegression, RegressionReport, ResultKey,
};
use ignite_core::protocol::tickets::{BatchRequest, Operation, Precondition, Status, TicketFields};
use ignite_core::time::Timestamp;
use ignite_core::tipround::CulpritSearch;
use ignite_store::hub::batch::{self, BatchOutcome};
use ignite_store::hub::{tickets, tips};
use ignite_store::{Result, StoreError};

use crate::routes::cloud::{BundleTarget, redact_text};
use crate::upkeep::filing::{self, Author, Filing, UPKEEP};
use crate::upkeep::{regressions, signature::Signature};

/// The metadata key of a request for the fleet to verify staging failures. Its value is a
/// [`Request`].
pub(crate) const VERIFICATION_KEY: &str = "baseline_verification";

pub(in crate::routes) fn resolve(
    conn: &mut Connection,
    target: &BundleTarget,
    landing: &str,
    report: &BaselineFailure,
    now: Timestamp,
) -> Result<BaselineResolution> {
    let tip = ignite_git::refs::remote_tip(&target.repo, &target.remote, &target.staging)
        .map_err(|error| StoreError::Invalid(error.to_string()))?;
    if tip != report.baseline {
        return Ok(BaselineResolution::Moved { tip });
    }

    let check = report.key.check.as_str();
    if check.len() > 512 || redact_text(check) != check {
        return Err(StoreError::Rejected(
            "invalid check name for verification".to_owned(),
        ));
    }
    let cached = cached_evidence(conn, report)?;
    match cached.as_ref() {
        Some(result) if result.verification && result.outcome == "pass" => {
            return Ok(BaselineResolution::Passed);
        }
        Some(result) if result.verification && result.outcome == "fail" => {}
        Some(result) if result.outcome == "pass" => {
            return request_verification(conn, landing, report, now);
        }
        _ if !observed_failure(conn, report)? => {
            return request_verification(conn, landing, report, now);
        }
        _ => {}
    }
    let machine = cached.as_ref().map(|result| result.machine.as_str());
    if let Some(ticket) = file_repair(conn, target, report, machine, now)? {
        return Ok(BaselineResolution::Repair { ticket });
    }
    request_verification(conn, landing, report, now)
}

struct CachedEvidence {
    outcome: String,
    machine: String,
    verification: bool,
}

/// A fleet run recorded under a hub-owned verification request for the baseline binds the input
/// hash to the commit it tested. The request may list other checks too: the result's own key
/// must still match the report exactly.
fn cached_evidence(conn: &Connection, report: &BaselineFailure) -> Result<Option<CachedEvidence>> {
    Ok(conn
        .query_row(
            "SELECT r.outcome, r.machine, EXISTS (
                 SELECT 1 FROM records b JOIN tickets t ON t.id = b.ticket
                 WHERE b.id = r.record AND b.machine = r.machine AND b.verb = 'test'
                   AND b.family = ?4 AND b.commit_sha = ?5 AND t.created_by = ?6
                   AND json_extract(t.metadata, ?7) = ?5
             ) FROM results r WHERE r.check_name = ?1 AND r.hash = ?2 AND r.platform = ?3
                  AND r.machine NOT GLOB 'cloud-*'",
            params![
                report.key.check.as_str(),
                report.key.hash.as_str(),
                report.key.platform.map_or("", Os::as_str),
                report.key.check.family(),
                report.baseline.as_str(),
                UPKEEP.actor,
                format!("$.{VERIFICATION_KEY}.baseline"),
            ],
            |row| {
                Ok(CachedEvidence {
                    outcome: row.get(0)?,
                    machine: row.get(1)?,
                    verification: row.get(2)?,
                })
            },
        )
        .optional()?)
}

/// Tip verification also records exact result keys at the commit where the fleet saw them.
fn observed_failure(conn: &Connection, report: &BaselineFailure) -> Result<bool> {
    let rows = conn
        .query_row(
            "SELECT observed_failures, json_extract(failure, '$.checks')
             FROM tips WHERE commit_sha = ?1 AND state != 'verified'",
            [report.baseline.as_str()],
            |row| Ok([row.get::<_, Option<String>>(0)?, row.get(1)?]),
        )
        .optional()?;
    for text in rows.into_iter().flatten().flatten() {
        let keys: Vec<ignite_core::protocol::hub::ResultKey> =
            serde_json::from_str(&text).map_err(|error| StoreError::Invalid(error.to_string()))?;
        if keys.contains(&report.key) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn file_repair(
    conn: &mut Connection,
    target: &BundleTarget,
    failure: &BaselineFailure,
    machine: Option<&str>,
    now: Timestamp,
) -> Result<Option<TicketId>> {
    let baseline = &failure.baseline;
    tips::seen(conn, baseline.as_str(), now)?;
    let good = ignite_git::refs::cached_tip(&target.repo, &target.remote, &target.master)
        .ok()
        .filter(|good| {
            good != baseline
                && ignite_git::refs::is_ancestor(&target.repo, good, baseline).unwrap_or(false)
        });
    let search = if good.is_some() && machine.is_some() {
        None
    } else {
        Some(CulpritSearch::NotRun {
            why: "the hub has no verified ancestor or fleet machine for a historical search"
                .to_owned(),
        })
    };
    let author = Author {
        machine: machine.unwrap_or(UPKEEP.machine),
        ..UPKEEP
    };
    let report = RegressionReport {
        check: failure.key.check.clone(),
        first_bad: baseline.clone(),
        last_good: good.unwrap_or_else(|| baseline.clone()),
        caused_by: None,
        output: format!(
            "Fleet verification confirmed {} at staging {baseline} with input hash {}. \
             The cloud landing reported candidate input hash {}.",
            failure.key.check, failure.key.hash, failure.candidate_hash
        ),
        suspects: Vec::new(),
        platform: failure.key.platform,
        search,
        found_by: FoundBy::Landing,
        detected_at: Some(baseline.clone()),
    };
    let id = if report.search.is_none() {
        regressions::landing::file(
            conn,
            author,
            &LandingRegression {
                report,
                inputs: Vec::new(),
                input_hash: Some(failure.key.hash.clone()),
            },
            now,
        )?
    } else {
        regressions::file(conn, author, &report, now)?.0
    };
    let open = tickets::load(conn, &id)?.is_some_and(|ticket| ticket.status != Status::Closed);
    open.then(|| {
        id.parse()
            .map_err(|error: ignite_core::ids::IdError| StoreError::Invalid(error.to_string()))
    })
    .transpose()
}

/// How many checks a verification request's body lists. Its metadata keeps every check.
pub(crate) const LISTED_CHECKS: usize = 50;

/// What a verification request stores under [`VERIFICATION_KEY`]: the landing and the staging
/// commit it reported, and every check it asked the fleet to run there. Upkeep and the
/// filing-loop detector read only `baseline`, which tickets filed before the grouping also have.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Request {
    pub baseline: Commit,
    pub landing: String,
    pub platform: Option<Os>,
    pub checks: Vec<RequestedCheck>,
}

/// One check of a verification request, with both of the input hashes the landing saw.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct RequestedCheck {
    pub key: ResultKey,
    pub candidate_hash: InputHash,
}

impl Request {
    fn title(&self) -> String {
        match self.checks.as_slice() {
            [one] => format!("Verify staging failure of {}", one.key.check),
            [first, rest @ ..] => format!(
                "Verify staging failures of {} and {} more",
                first.key.check,
                rest.len()
            ),
            [] => "Verify staging failures".to_owned(),
        }
    }

    fn body(&self) -> String {
        let Self {
            baseline,
            landing,
            platform,
            checks,
        } = self;
        let listed = &checks[..checks.len().min(LISTED_CHECKS)];
        let mut lines = listed
            .iter()
            .map(|check| {
                format!(
                    "- `{}`: staging input hash {}, candidate input hash {}",
                    check.key.check, check.key.hash, check.candidate_hash
                )
            })
            .collect::<Vec<_>>();
        let unlisted = checks.len() - listed.len();
        if unlisted > 0 {
            lines.push(format!(
                "- and {unlisted} more, which this ticket's `{VERIFICATION_KEY}` metadata lists"
            ));
        }
        let names = listed
            .iter()
            .map(|check| check.key.check.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        format!(
            "The cloud landing of {landing} saw these checks fail at staging as well as on its \
             candidate. Verify them independently on {} at staging commit {baseline}.\n\n{}\n\n\
             Fetch staging. If it has advanced, close this request as superseded. Otherwise, check \
             out the staging commit in this ticket's clean build tree and run every check in one \
             call, so the hub records each result: `ignite test --rerun {names}`. Restore the \
             ticket branch. Close the request once every check has a pass or confirmed failure, \
             and release it with the reason if a run is inconclusive. The original landing reads \
             each check's fleet result on retry.",
            platform.map_or("any supported platform", Os::as_str),
            lines.join("\n"),
        )
    }
}

/// Files a ticket asking the fleet to run the check at the baseline, or adds the check to the
/// open request the same landing already has for this baseline and platform: one cloud landing
/// whose failures share one cause, such as a test module that fails only in the container, used
/// to file one ticket per test, and on December 13 eighteen of them took most of an hour's
/// automatic filing limit and a fleet session each. The ticket's result is the recorded runs,
/// not a landing, so the filing-loop detector counts a test recorded at the baseline as a
/// result. Upkeep closes a request nobody has claimed once `staging` moves past its baseline
/// ([`crate::upkeep::verifications`]), since it can no longer be answered.
fn request_verification(
    conn: &mut Connection,
    landing: &str,
    report: &BaselineFailure,
    now: Timestamp,
) -> Result<BaselineResolution> {
    let BaselineFailure {
        baseline,
        key,
        candidate_hash,
    } = report;
    let signature = Signature {
        subject: landing.to_owned(),
        category: "baseline-verification".to_owned(),
        platform: key.platform.map_or("", Os::as_str).to_owned(),
        diagnostic: baseline.to_string(),
    };
    let check = RequestedCheck {
        key: key.clone(),
        candidate_hash: candidate_hash.clone(),
    };
    let id = if let Some(open) = filing::open_ticket(conn, &signature)? {
        open
    } else {
        let request = Request {
            baseline: baseline.clone(),
            landing: landing.to_owned(),
            platform: key.platform,
            checks: vec![check.clone()],
        };
        filing::file(conn, UPKEEP, &Filing {
                evidence: format!("{} {} {}", key.check, signature.platform, key.hash),
                signature,
                fields: TicketFields {
                    title: Some(request.title()),
                    body: Some(request.body()),
                    acceptance: Some("Record each listed check's outcome on the stated baseline or confirm that staging superseded it.".to_owned()),
                    metadata: Some(BTreeMap::from([(VERIFICATION_KEY.to_owned(), json!(request))])),
                    labels: Some(vec!["needs:fleet".to_owned(), "tier:light".to_owned()]),
                    needs_os: Some(key.platform),
                    priority: Some(1),
                    estimate_minutes: Some(Some(10)),
                    ..TicketFields::default()
                },
                deps: Vec::new(),
                released: true,
                person: false,
                any_machine: false,
            }, now)?
            .ticket
    };
    add_check(conn, &id, &check, now)?;
    let ticket = id
        .parse()
        .map_err(|error: ignite_core::ids::IdError| StoreError::Invalid(error.to_string()))?;
    Ok(BaselineResolution::Verification { ticket })
}

/// Adds `check` to the request `id` unless it already lists it, and rewrites the title and body
/// to match. A worker who already claimed the request also gets a comment naming the new check.
fn add_check(
    conn: &mut Connection,
    id: &str,
    check: &RequestedCheck,
    now: Timestamp,
) -> Result<()> {
    for _ in 0..ATTEMPTS {
        let Some(ticket) = tickets::load(conn, id)? else {
            return Ok(());
        };
        // A report held back by a filing-loop ticket names that ticket, which lists no checks.
        let Some(Ok(mut request)) = ticket
            .metadata
            .get(VERIFICATION_KEY)
            .map(|value| serde_json::from_value::<Request>(value.clone()))
        else {
            return Ok(());
        };
        if request.checks.iter().any(|listed| listed.key == check.key) {
            return Ok(());
        }
        request.checks.push(check.clone());
        let mut ops = vec![Operation::Update {
            id: id.to_owned(),
            set: Some(TicketFields {
                title: Some(request.title()),
                body: Some(request.body()),
                ..TicketFields::default()
            }),
            add_labels: Vec::new(),
            remove_labels: Vec::new(),
            set_meta: BTreeMap::from([(VERIFICATION_KEY.to_owned(), json!(request))]),
            unset_meta: Vec::new(),
        }];
        if ticket.status == Status::InProgress {
            ops.push(Operation::Comment {
                id: id.to_owned(),
                text: format!(
                    "The landing also saw `{}` fail at this staging commit (staging input hash \
                     {}, candidate input hash {}). Run it as well: `ignite test --rerun {}`.",
                    check.key.check, check.key.hash, check.candidate_hash, check.key.check
                ),
            });
        }
        let batch = BatchRequest {
            preconditions: vec![Precondition::Version {
                id: ticket.id.clone(),
                version: ticket.version,
            }],
            ops,
        };
        if matches!(
            batch::apply(conn, &batch, UPKEEP.actor, UPKEEP.machine, now)?,
            BatchOutcome::Applied(_)
        ) {
            return Ok(());
        }
    }
    Err(StoreError::Invalid(format!(
        "adding {} to verification request {id} did not commit after {ATTEMPTS} attempts",
        check.key.check
    )))
}

/// How many times [`add_check`] rereads a request that another write changed meanwhile.
const ATTEMPTS: usize = 5;
