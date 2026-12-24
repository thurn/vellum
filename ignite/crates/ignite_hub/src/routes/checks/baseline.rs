//! A cloud landing's report can request a fleet run. Only a fleet result for the exact check,
//! platform and input hash, recorded under such a request at a commit of `staging`, can allow a
//! retry to leave the check out of the gate. The commit may be older than the tip: `staging`
//! moves every few minutes, and a result with the same input hash says the same about both.

use std::collections::BTreeMap;
use std::path::Path;

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::json;

use ignite_core::config::Os;
use ignite_core::ids::{Commit, InputHash, TicketId};
use ignite_core::protocol::hub::{
    BaselineFailure, BaselineResolution, FoundBy, LandingRegression, RegressionReport, ResultKey,
};
use ignite_core::protocol::tickets::{
    BatchRequest, Operation, Precondition, Status, Ticket, TicketFields,
};
use ignite_core::shares::URGENT_TICKET_ALLOCATION;
use ignite_core::time::Timestamp;
use ignite_core::tipround::CulpritSearch;
use ignite_store::hub::batch::{self, BatchOutcome};
use ignite_store::hub::{tickets, tips};
use ignite_store::{Result, StoreError};

use crate::routes::cloud::{BundleTarget, redact_text};
use crate::staging_landings::StagingRepo;
use crate::upkeep::filing::{self, Author, Filing, UPKEEP};
use crate::upkeep::{regressions, signature::Signature};

/// The metadata key of a request for the fleet to verify staging failures. Its value is a
/// [`Request`].
pub(crate) const VERIFICATION_KEY: &str = "baseline_verification";

/// The checkout, remote and `master` branch a repair's last good commit is read from.
#[derive(Clone, Copy)]
pub(crate) struct Checkout<'a> {
    repo: &'a Path,
    remote: &'a str,
    master: &'a str,
}

impl<'a> From<&'a BundleTarget> for Checkout<'a> {
    fn from(target: &'a BundleTarget) -> Self {
        Self {
            repo: &target.repo,
            remote: &target.remote,
            master: &target.master,
        }
    }
}

impl<'a> From<&'a StagingRepo> for Checkout<'a> {
    fn from(staging: &'a StagingRepo) -> Self {
        Self {
            repo: &staging.repo,
            remote: &staging.remote,
            master: &staging.master,
        }
    }
}

pub(in crate::routes) fn resolve(
    conn: &mut Connection,
    target: &BundleTarget,
    landing: &str,
    report: &BaselineFailure,
    now: Timestamp,
) -> Result<BaselineResolution> {
    let tip = ignite_git::refs::remote_tip(&target.repo, &target.remote, &target.staging)
        .map_err(|error| StoreError::Invalid(error.to_string()))?;
    let moved = tip != report.baseline;
    if moved && !(report.superseded && on_staging(&target.repo, &report.baseline, &tip)?) {
        return Ok(BaselineResolution::Moved { tip });
    }

    let check = report.key.check.as_str();
    if check.len() > 512 || redact_text(check) != check {
        return Err(StoreError::Rejected(
            "invalid check name for verification".to_owned(),
        ));
    }
    let cached = cached_evidence(conn, &target.repo, report)?;
    match cached.as_ref() {
        Some(result) if result.verification && result.outcome == "pass" => {
            return Ok(BaselineResolution::Passed);
        }
        // The commits since may have fixed the check, so no repair is filed at an older commit.
        // Until the fleet has answered, a request loses nothing by naming one: it asks for a run
        // at that commit or a newer one.
        Some(result) if moved && result.verification => {
            return Ok(BaselineResolution::Moved { tip });
        }
        _ if moved => return request_verification(conn, landing, report, now),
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
    if let Some(ticket) = file_repair(conn, target.into(), report, machine, now)? {
        return Ok(BaselineResolution::Repair { ticket });
    }
    request_verification(conn, landing, report, now)
}

struct CachedEvidence {
    outcome: String,
    machine: String,
    verification: bool,
}

/// The fleet's result for the report's exact key. It verifies the failure when it was recorded
/// under a hub-owned verification request, at the reported tip or an earlier commit of
/// `staging`: the key's input hash already says that the check's inputs are the same at both.
fn cached_evidence(
    conn: &Connection,
    repo: &Path,
    report: &BaselineFailure,
) -> Result<Option<CachedEvidence>> {
    let row = conn
        .query_row(
            "SELECT r.outcome, r.machine, (
                 SELECT b.commit_sha FROM records b JOIN tickets t ON t.id = b.ticket
                 WHERE b.id = r.record AND b.machine = r.machine AND b.verb = 'test'
                   AND b.family = ?4 AND t.created_by = ?5
                   AND json_extract(t.metadata, ?6) IS NOT NULL
             ) FROM results r WHERE r.check_name = ?1 AND r.hash = ?2 AND r.platform = ?3
                  AND r.machine NOT GLOB 'cloud-*'",
            params![
                report.key.check.as_str(),
                report.key.hash.as_str(),
                report.key.platform.map_or("", Os::as_str),
                report.key.check.family(),
                UPKEEP.actor,
                format!("$.{VERIFICATION_KEY}"),
            ],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                ))
            },
        )
        .optional()?;
    let Some((outcome, machine, commit)) = row else {
        return Ok(None);
    };
    let verification = match commit.and_then(|commit| commit.parse::<Commit>().ok()) {
        Some(commit) => on_staging(repo, &commit, &report.baseline)?,
        None => false,
    };
    Ok(Some(CachedEvidence {
        outcome,
        machine,
        verification,
    }))
}

/// Whether `commit` is the `staging` commit `tip` or an ancestor of it.
pub(crate) fn on_staging(repo: &Path, commit: &Commit, tip: &Commit) -> Result<bool> {
    if commit == tip {
        return Ok(true);
    }
    ignite_git::refs::is_ancestor(repo, commit, tip)
        .map_err(|error| StoreError::Invalid(error.to_string()))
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

/// Files the repair of a failure the fleet confirmed, or returns the open one the check already
/// has. `None` means the check's repair has closed and this failure does not reopen it.
pub(crate) fn file_repair(
    conn: &mut Connection,
    target: Checkout<'_>,
    failure: &BaselineFailure,
    machine: Option<&str>,
    now: Timestamp,
) -> Result<Option<TicketId>> {
    let baseline = &failure.baseline;
    tips::seen(conn, baseline.as_str(), now)?;
    let good = ignite_git::refs::cached_tip(target.repo, target.remote, target.master)
        .ok()
        .filter(|good| {
            good != baseline
                && ignite_git::refs::is_ancestor(target.repo, good, baseline).unwrap_or(false)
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

/// What a verification request stores under [`VERIFICATION_KEY`]: the landing, the staging tip
/// the request now names, and every check the landing asked the fleet to run.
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
    /// The older staging commit the hashes were computed at, once the request names a newer one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hashed_at: Option<Commit>,
    /// The repair upkeep filed when the fleet confirmed the failure, so it files only one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repair: Option<TicketId>,
}

impl Request {
    /// Reads the request `ticket` holds. A filing-loop ticket that holds a report back has none.
    pub(crate) fn of(ticket: &Ticket) -> Option<Self> {
        serde_json::from_value(ticket.metadata.get(VERIFICATION_KEY)?.clone()).ok()
    }

    /// Makes the request name the staging commit `tip`, keeping the commit each check's hashes
    /// were computed at. Returns whether anything changed.
    pub(crate) fn move_to(&mut self, tip: &Commit) -> bool {
        if self.baseline == *tip {
            return false;
        }
        for check in &mut self.checks {
            check.hashed_at.get_or_insert_with(|| self.baseline.clone());
        }
        self.baseline = tip.clone();
        true
    }

    /// Lists `check`, replacing an entry whose hashes are for other inputs or an older commit.
    /// Returns whether anything changed.
    fn list(&mut self, check: &RequestedCheck) -> bool {
        let same = |listed: &&mut RequestedCheck| {
            listed.key.check == check.key.check && listed.key.platform == check.key.platform
        };
        match self.checks.iter_mut().find(same) {
            Some(listed) if listed.key == check.key && listed.hashed_at.is_none() => false,
            Some(listed) => {
                *listed = check.clone();
                true
            }
            None => {
                self.checks.push(check.clone());
                true
            }
        }
    }

    /// Writes this request over the one the ticket `id` holds.
    pub(crate) fn update(&self, id: &str) -> Operation {
        Operation::Update {
            id: id.to_owned(),
            set: Some(TicketFields {
                title: Some(self.title()),
                body: Some(self.body()),
                ..TicketFields::default()
            }),
            add_labels: Vec::new(),
            remove_labels: Vec::new(),
            set_meta: BTreeMap::from([(VERIFICATION_KEY.to_owned(), json!(self))]),
            unset_meta: Vec::new(),
        }
    }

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
                let hashed_at = check
                    .hashed_at
                    .as_ref()
                    .map_or_else(String::new, |commit| format!(" (computed at {commit})"));
                format!(
                    "- `{}`: staging input hash {}, candidate input hash {}{hashed_at}",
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
        let older = if checks.iter().any(|check| check.hashed_at.is_some()) {
            "Staging has advanced since the landing computed the hashes marked with a commit, so \
             they may differ now. Your run records the new ones.\n\n"
        } else {
            ""
        };
        format!(
            "The cloud landing of {landing} saw these checks fail at staging as well as on its \
             candidate, and waits for this request. Verify them independently on {} at staging \
             commit {baseline}, or a newer one if staging has advanced.\n\n{}\n\n{older}\
             Fetch staging, check out its newest commit in this ticket's clean build tree and run \
             every check in one call, so the hub records each result: \
             `ignite test --rerun {names}`. If staging advances after that, keep the result: it \
             counts for as long as the check's inputs stay the same. Restore the ticket branch. \
             Close the request once every check has a pass or confirmed failure, and release it \
             with the reason if a run is inconclusive. The hub files the repair of a confirmed \
             failure itself, and the original landing reads each check's fleet result on retry.",
            platform.map_or("any supported platform", Os::as_str),
            lines.join("\n"),
        )
    }
}

/// Files a ticket asking the fleet to run the check at the baseline, or adds the check to the
/// request the same landing already has open for this platform: one cloud landing
/// whose failures share one cause, such as a test module that fails only in the container, used
/// to file one ticket per test, and on December 13 eighteen of them took most of an hour's
/// automatic filing limit and a fleet session each. An open request filed at an older staging
/// commit is moved to this one, so a landing never has two open for one check. The ticket's
/// result is the recorded runs, not a landing, so the filing-loop detector counts a recorded
/// test as a result. Upkeep keeps an unclaimed request at the `staging` tip and closes it with
/// its landing ([`crate::upkeep::verifications`]).
///
/// A finished landing waits on each request, so it is filed at P0 and at the allocation that
/// starts a ticket even on a full fleet.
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
        superseded: _,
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
        hashed_at: None,
        repair: None,
    };
    let id = if let Some(open) = open_request(conn, landing, key.platform)? {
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
                    acceptance: Some("Record each listed check's outcome at the stated staging commit or a newer one.".to_owned()),
                    metadata: Some(BTreeMap::from([(VERIFICATION_KEY.to_owned(), json!(request))])),
                    labels: Some(vec!["needs:fleet".to_owned(), "tier:light".to_owned()]),
                    needs_os: Some(key.platform),
                    priority: Some(0),
                    allocation: Some(Some(URGENT_TICKET_ALLOCATION)),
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
    add_check(conn, &id, baseline, &check, now)?;
    let ticket = id
        .parse()
        .map_err(|error: ignite_core::ids::IdError| StoreError::Invalid(error.to_string()))?;
    Ok(BaselineResolution::Verification { ticket })
}

/// The request `landing` has open for `platform`, whatever staging commit it names.
fn open_request(conn: &Connection, landing: &str, platform: Option<Os>) -> Result<Option<String>> {
    Ok(conn
        .query_row(
            &format!(
                "SELECT id FROM tickets
                 WHERE status != 'closed' AND created_by = ?1
                   AND metadata ->> '$.{VERIFICATION_KEY}.landing' = ?2
                   AND COALESCE(metadata ->> '$.{VERIFICATION_KEY}.platform', '') = ?3
                 ORDER BY created_at, id LIMIT 1"
            ),
            params![UPKEEP.actor, landing, platform.map_or("", Os::as_str)],
            |row| row.get(0),
        )
        .optional()?)
}

/// Makes the request `id` name `baseline` and list `check` as the landing saw it there, and
/// rewrites the title and body to match. A worker who already claimed the request also gets a
/// comment naming the check, unless the request already listed it with the same input hash.
fn add_check(
    conn: &mut Connection,
    id: &str,
    baseline: &Commit,
    check: &RequestedCheck,
    now: Timestamp,
) -> Result<()> {
    for _ in 0..ATTEMPTS {
        let Some(ticket) = tickets::load(conn, id)? else {
            return Ok(());
        };
        // A report held back by a filing-loop ticket names that ticket, which lists no checks.
        let Some(mut request) = Request::of(&ticket) else {
            return Ok(());
        };
        let known = request.checks.iter().any(|listed| listed.key == check.key);
        let moved = request.move_to(baseline);
        if !request.list(check) && !moved {
            return Ok(());
        }
        let mut ops = vec![request.update(id)];
        if ticket.status == Status::InProgress && !known {
            ops.push(Operation::Comment {
                id: id.to_owned(),
                text: format!(
                    "The landing saw `{}` fail at staging commit {baseline} (staging input hash \
                     {}, candidate input hash {}). Run it at that commit or a newer one as well: \
                     `ignite test --rerun {}`.",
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
