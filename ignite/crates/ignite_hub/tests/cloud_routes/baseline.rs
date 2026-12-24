use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::ResultCost;
use ignite_core::protocol::hub::{
    BaselineFailure, BaselineResolution, NewResult, TipCheckFailures,
};
use ignite_store::hub::{results, tickets, tips};
use rusqlite::{Connection, params};

use super::support::*;

fn setup(name: &str) -> (Hubs, Tokens, BaselineFailure) {
    let hubs = Hubs::start(name);
    let checkout = hubs.dir.join("checkout");
    git(&checkout, &["push", "--quiet", "origin", "HEAD:staging"]);
    let report = BaselineFailure {
        baseline: git(&checkout, &["rev-parse", "HEAD"])
            .trim()
            .parse()
            .unwrap(),
        key: ignite_core::protocol::hub::ResultKey {
            check: "unit:failure".parse().unwrap(),
            platform: Some(ignite_core::config::Os::Linux),
            hash: "a".repeat(64).parse().unwrap(),
        },
        candidate_hash: "b".repeat(64).parse().unwrap(),
        superseded: false,
        waiting: None,
    };
    let ticket = hubs.create("Cloud landing", None);
    let tokens = hubs.session(&ticket);
    let work = Some(tokens.work.as_str());
    let pending = hubs.cloud(
        "POST",
        "/baseline-failure",
        work,
        &serde_json::to_vec(&report).unwrap(),
    );
    assert_eq!(pending.status, 409, "{}", pending.text());
    let claim = hubs.cloud("POST", "/claim", work, br#"{"tree":"checkout"}"#);
    assert_eq!(claim.status, 200, "{}", claim.text());
    (hubs, tokens, report)
}

fn send_report(hubs: &Hubs, tokens: &Tokens, report: &BaselineFailure) -> BaselineResolution {
    let reply = hubs.cloud(
        "POST",
        "/baseline-failure",
        Some(&tokens.work),
        &serde_json::to_vec(report).unwrap(),
    );
    assert_eq!(reply.status, 200, "{}", reply.text());
    serde_json::from_slice(&reply.body).unwrap()
}

/// Lands an empty commit on `staging` and returns the new tip.
fn advance_staging(hubs: &Hubs) -> ignite_core::ids::Commit {
    let checkout = hubs.dir.join("checkout");
    git(
        &checkout,
        &["commit", "--quiet", "--allow-empty", "-m", "advance"],
    );
    git(&checkout, &["push", "--quiet", "origin", "HEAD:staging"]);
    git(&checkout, &["rev-parse", "HEAD"])
        .trim()
        .parse()
        .unwrap()
}

fn store_result(
    conn: &mut Connection,
    report: &BaselineFailure,
    verification: &str,
    commit: &str,
    outcome: Outcome,
) {
    conn.execute(
        "INSERT INTO records (machine, ticket, verb, class, family, queued_s, wall_s,
                              cpu_s, peak_mb, commit_sha, ignite, at)
         VALUES ('m-1', ?1, 'test', 'agent', 'unit', 0, 0, 0, 0, ?2, 'v', ?3)",
        params![verification, commit, now().to_string()],
    )
    .unwrap();
    results::store(
        conn,
        &[NewResult {
            key: report.key.clone(),
            outcome,
            machine: "m-1".parse().unwrap(),
            record: ignite_core::ids::RecordId(conn.last_insert_rowid().try_into().unwrap()),
            output: None,
            tail: None,
            cost: ResultCost::default(),
            areas: Vec::new(),
            stage: None,
        }],
        now(),
    )
    .unwrap();
}

#[test]
fn a_cloud_baseline_needs_fleet_evidence_and_reuses_one_verification_and_repair() {
    let (hubs, tokens, mut report) = setup("baseline");
    let body = serde_json::to_vec(&report).unwrap();
    for token in [None, Some(tokens.report.as_str())] {
        assert_eq!(
            hubs.cloud("POST", "/baseline-failure", token, &body).status,
            401
        );
    }
    assert_eq!(
        hubs.cloud("POST", "/regressions/landing", Some(&tokens.work), &body)
            .status,
        404
    );

    let requested = send_report(&hubs, &tokens, &report);
    let BaselineResolution::Verification { ticket } = &requested else {
        panic!("expected a verification ticket, got {requested:?}");
    };
    let mut conn = hubs.db();
    let verification = tickets::load(&conn, ticket.as_str()).unwrap().unwrap();
    assert!(
        verification
            .labels
            .iter()
            .any(|label| label == "needs:fleet")
    );
    assert_eq!(verification.needs_os, report.key.platform);
    assert_eq!(
        (verification.priority, verification.allocation),
        (0, Some(1000))
    );
    assert_eq!(
        verification.metadata["baseline_verification"],
        serde_json::json!({
            "baseline": report.baseline,
            "landing": tokens.ticket,
            "platform": report.key.platform,
            "checks": [{"key": report.key, "candidate_hash": report.candidate_hash}],
        })
    );
    report.candidate_hash = "c".repeat(64).parse().unwrap();
    assert_eq!(send_report(&hubs, &tokens, &report), requested);

    // A run at a commit that is not on `staging` proves nothing.
    let elsewhere = "e".repeat(40);
    store_result(
        &mut conn,
        &report,
        ticket.as_str(),
        &elsewhere,
        Outcome::Fail,
    );
    assert_eq!(send_report(&hubs, &tokens, &report), requested);
    assert!(tips::open_regressions(&conn).unwrap().is_empty());

    store_result(
        &mut conn,
        &report,
        ticket.as_str(),
        report.baseline.as_str(),
        Outcome::Fail,
    );
    let confirmed = send_report(&hubs, &tokens, &report);
    let BaselineResolution::Repair { ticket: repair } = &confirmed else {
        panic!("expected a repair ticket, got {confirmed:?}");
    };
    assert_eq!(send_report(&hubs, &tokens, &report), confirmed);
    assert_eq!(
        tips::open_regressions(&conn).unwrap(),
        vec![(report.key.check.to_string(), repair.to_string())]
    );

    let tip = advance_staging(&hubs);
    assert_eq!(
        send_report(&hubs, &tokens, &report),
        BaselineResolution::Moved { tip }
    );
    assert_eq!(tips::open_regressions(&conn).unwrap().len(), 1);
}

#[test]
fn a_fleet_pass_of_the_exact_baseline_keeps_the_failed_cloud_gate_blocked() {
    let (hubs, tokens, report) = setup("baseline-pass");
    let BaselineResolution::Verification { ticket } = send_report(&hubs, &tokens, &report) else {
        panic!("expected a verification ticket");
    };
    let mut conn = hubs.db();
    store_result(
        &mut conn,
        &report,
        ticket.as_str(),
        report.baseline.as_str(),
        Outcome::Pass,
    );
    assert_eq!(
        send_report(&hubs, &tokens, &report),
        BaselineResolution::Passed
    );
    assert!(tips::open_regressions(&conn).unwrap().is_empty());
}

#[test]
fn a_trusted_tip_observation_corroborates_only_the_exact_platform_and_input_hash() {
    let (hubs, tokens, report) = setup("baseline-tip-evidence");
    let mut conn = hubs.db();
    tips::seen(&conn, report.baseline.as_str(), now()).unwrap();
    tips::note_check_failures(
        &mut conn,
        &TipCheckFailures {
            commit: report.baseline.clone(),
            checks: vec![report.key.clone()],
        },
    )
    .unwrap();

    let mut different_key = report.clone();
    different_key.key.platform = None;
    assert!(matches!(
        send_report(&hubs, &tokens, &different_key),
        BaselineResolution::Verification { .. }
    ));
    different_key.key = report.key.clone();
    different_key.key.hash = "d".repeat(64).parse().unwrap();
    assert!(matches!(
        send_report(&hubs, &tokens, &different_key),
        BaselineResolution::Verification { .. }
    ));
    assert!(tips::open_regressions(&conn).unwrap().is_empty());
    assert!(matches!(
        send_report(&hubs, &tokens, &report),
        BaselineResolution::Repair { .. }
    ));
}

/// One cloud landing whose failures share a cause, such as a test module that fails only in the
/// container, reports many checks at one baseline. They share one request, and each check's own
/// fleet result answers the landing's retry.
#[test]
fn a_cloud_landing_files_one_verification_for_every_check_at_one_baseline() {
    let (hubs, tokens, first) = setup("baseline-group");
    let reports: Vec<BaselineFailure> = (0..18)
        .map(|n| {
            let mut report = first.clone();
            report.key.check = format!("unit:module-{n}").parse().unwrap();
            report
        })
        .collect();
    let mut filed = Vec::new();
    for report in &reports {
        let BaselineResolution::Verification { ticket } = send_report(&hubs, &tokens, report)
        else {
            panic!("expected a verification ticket");
        };
        filed.push(ticket);
    }
    let ticket = filed[0].clone();
    assert!(filed.iter().all(|id| *id == ticket), "{filed:?}");
    // A retry reports the same checks again and changes nothing.
    assert_eq!(
        send_report(&hubs, &tokens, &reports[3]),
        BaselineResolution::Verification {
            ticket: ticket.clone()
        }
    );

    let mut conn = hubs.db();
    let requests: i64 = conn
        .query_row(
            "SELECT count(*) FROM tickets
             WHERE json_extract(metadata, '$.baseline_verification') IS NOT NULL",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(requests, 1);
    let request = tickets::load(&conn, ticket.as_str()).unwrap().unwrap();
    let checks = request.metadata["baseline_verification"]["checks"]
        .as_array()
        .unwrap();
    assert_eq!(checks.len(), reports.len());
    let body = request.body;
    let command = reports
        .iter()
        .map(|report| report.key.check.to_string())
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        body.contains(&format!("ignite test --rerun {command}")),
        "{body}"
    );
    assert_eq!(
        request.title,
        "Verify staging failures of unit:module-0 and 17 more"
    );

    for report in &reports {
        store_result(
            &mut conn,
            report,
            ticket.as_str(),
            report.baseline.as_str(),
            Outcome::Pass,
        );
        assert_eq!(
            send_report(&hubs, &tokens, report),
            BaselineResolution::Passed
        );
    }
}

/// `staging` moves every few minutes, so the fleet's answer usually arrives for an older tip. It
/// still answers the landing while the check's input hash is the same, and never after it differs.
#[test]
fn a_failure_confirmed_at_an_older_tip_counts_only_while_the_inputs_are_the_same() {
    let (hubs, tokens, mut report) = setup("baseline-moved-fail");
    let BaselineResolution::Verification { ticket } = send_report(&hubs, &tokens, &report) else {
        panic!("expected a verification ticket");
    };
    let mut conn = hubs.db();
    store_result(
        &mut conn,
        &report,
        ticket.as_str(),
        report.baseline.as_str(),
        Outcome::Fail,
    );
    report.baseline = advance_staging(&hubs);

    let mut changed = report.clone();
    changed.key.hash = "d".repeat(64).parse().unwrap();
    // The landing's open request is moved to the new tip; it never has two for one check.
    assert_eq!(
        send_report(&hubs, &tokens, &changed),
        BaselineResolution::Verification {
            ticket: ticket.clone()
        }
    );
    assert!(tips::open_regressions(&conn).unwrap().is_empty());
    let request = tickets::load(&conn, ticket.as_str()).unwrap().unwrap();
    assert_eq!(
        request.metadata["baseline_verification"],
        serde_json::json!({
            "baseline": report.baseline,
            "landing": tokens.ticket,
            "platform": report.key.platform,
            "checks": [{"key": changed.key, "candidate_hash": changed.candidate_hash}],
        })
    );

    let answer = send_report(&hubs, &tokens, &report);
    let BaselineResolution::Repair { ticket: repair } = &answer else {
        panic!("expected a repair ticket, got {answer:?}");
    };
    assert_eq!(
        tips::open_regressions(&conn).unwrap(),
        vec![(report.key.check.to_string(), repair.to_string())]
    );
}

#[test]
fn a_pass_at_an_older_tip_with_the_same_inputs_blocks_the_landing() {
    let (hubs, tokens, mut report) = setup("baseline-moved-pass");
    let BaselineResolution::Verification { ticket } = send_report(&hubs, &tokens, &report) else {
        panic!("expected a verification ticket");
    };
    let mut conn = hubs.db();
    store_result(
        &mut conn,
        &report,
        ticket.as_str(),
        report.baseline.as_str(),
        Outcome::Pass,
    );
    report.baseline = advance_staging(&hubs);
    assert_eq!(
        send_report(&hubs, &tokens, &report),
        BaselineResolution::Passed
    );
}

/// A landing whose failure the fleet has yet to verify gets its request although `staging` has
/// moved. A failure the fleet verified at the older commit files no repair there, because the
/// commits since may have fixed it.
#[test]
fn a_superseded_baseline_asks_for_a_verification_and_never_files_a_repair() {
    let (hubs, tokens, mut report) = setup("baseline-superseded");
    let tip = advance_staging(&hubs);
    let moved = BaselineResolution::Moved { tip };
    assert_eq!(send_report(&hubs, &tokens, &report), moved);

    report.superseded = true;
    let requested = send_report(&hubs, &tokens, &report);
    let BaselineResolution::Verification { ticket } = &requested else {
        panic!("expected a verification ticket, got {requested:?}");
    };
    assert_eq!(send_report(&hubs, &tokens, &report), requested);

    let mut conn = hubs.db();
    let baseline = report.baseline.to_string();
    store_result(
        &mut conn,
        &report,
        ticket.as_str(),
        &baseline,
        Outcome::Fail,
    );
    assert_eq!(send_report(&hubs, &tokens, &report), moved);
    assert!(tips::open_regressions(&conn).unwrap().is_empty());

    // A commit that is not on `staging` is refused as before.
    report.baseline = "e".repeat(40).parse().unwrap();
    assert!(matches!(
        send_report(&hubs, &tokens, &report),
        BaselineResolution::Moved { .. }
    ));
}

/// A landing that waits asks every half minute, so its question must change nothing. A fleet run
/// at a newer commit answers it, and so does the end of the request.
#[test]
fn a_waiting_landing_learns_of_the_fleets_answer_and_records_nothing() {
    for (outcome, passed) in [(Outcome::Pass, true), (Outcome::Fail, false)] {
        let (hubs, tokens, report) = setup(&format!("baseline-waiting-{passed}"));
        let requested = send_report(&hubs, &tokens, &report);
        let BaselineResolution::Verification { ticket } = &requested else {
            panic!("expected a verification ticket, got {requested:?}");
        };
        let mut conn = hubs.db();
        let version = |conn: &Connection| {
            let request = tickets::load(conn, ticket.as_str()).unwrap().unwrap();
            request.version
        };
        let before = version(&conn);
        let mut question = report.clone();
        question.waiting = Some(ticket.clone());
        let tip = advance_staging(&hubs);
        assert_eq!(send_report(&hubs, &tokens, &question), requested);
        assert_eq!(version(&conn), before);

        store_result(&mut conn, &report, ticket.as_str(), tip.as_str(), outcome);
        let answer = if passed {
            BaselineResolution::Passed
        } else {
            BaselineResolution::Moved { tip }
        };
        assert_eq!(send_report(&hubs, &tokens, &question), answer);
        assert_eq!(version(&conn), before);
        assert!(tips::open_regressions(&conn).unwrap().is_empty());
    }
}

/// The fleet ran the check with newer inputs than the landing's, so no result has the hash the
/// landing asks about. It must not wait on, and its question must not file a second request.
#[test]
fn a_waiting_landing_goes_on_once_it_was_told_or_its_request_closed() {
    for told in [true, false] {
        let (hubs, tokens, report) = setup(&format!("baseline-waiting-told-{told}"));
        let request = verification(&hubs, &tokens, &report);
        let mut question = report.clone();
        question.waiting = Some(request.parse().unwrap());
        let conn = hubs.db();
        let change = if told {
            "UPDATE tickets SET metadata =
                 json_set(metadata, '$.baseline_verification.told', json_array(?2)) WHERE id = ?1"
        } else {
            "UPDATE tickets SET status = 'closed' WHERE id = ?1 AND ?2 != ''"
        };
        conn.execute(change, params![request, tokens.ticket])
            .unwrap();

        assert_eq!(
            send_report(&hubs, &tokens, &question),
            BaselineResolution::Moved {
                tip: report.baseline.clone()
            }
        );
        let requests: i64 = conn
            .query_row(
                "SELECT count(*) FROM tickets
                 WHERE json_extract(metadata, '$.baseline_verification') IS NOT NULL",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(requests, 1);
    }
}

/// A second cloud landing, in a session of its own, with its tree claimed.
fn second_landing(hubs: &Hubs) -> Tokens {
    let ticket = hubs.create("Another cloud landing", None);
    let tokens = hubs.session_as(&ticket, "cse_9876543210abcdefghijKLMN");
    let claim = hubs.cloud("POST", "/claim", Some(&tokens.work), br#"{"tree":"other"}"#);
    assert_eq!(claim.status, 200, "{}", claim.text());
    tokens
}

fn verification(hubs: &Hubs, tokens: &Tokens, report: &BaselineFailure) -> String {
    match send_report(hubs, tokens, report) {
        BaselineResolution::Verification { ticket } => ticket.to_string(),
        other => panic!("expected a verification ticket, got {other:?}"),
    }
}

/// On December 23 two landings that met the same failing check filed a request each, so two
/// workers would have built the same tests. They share an unclaimed request, which lists a check
/// once unless the two landings saw it with different `staging` input hashes.
#[test]
fn two_cloud_landings_share_an_unclaimed_request() {
    let (hubs, first, shared) = setup("baseline-shared");
    let second = second_landing(&hubs);
    let request = verification(&hubs, &first, &shared);

    let mut own = shared.clone();
    own.key.check = "unit:other".parse().unwrap();
    assert_eq!(verification(&hubs, &second, &shared), request);
    assert_eq!(verification(&hubs, &second, &own), request);
    let conn = hubs.db();
    let ticket = tickets::load(&conn, &request).unwrap().unwrap();
    assert_eq!(
        ticket.metadata["baseline_verification"]["checks"],
        serde_json::json!([
            {
                "key": shared.key,
                "candidate_hash": shared.candidate_hash,
                "landings": [first.ticket, second.ticket],
            },
            {
                "key": own.key,
                "candidate_hash": own.candidate_hash,
                "landings": [second.ticket],
            },
        ])
    );
    assert!(
        ticket
            .body
            .contains("`ignite test --rerun unit:failure unit:other`"),
        "{}",
        ticket.body
    );
    // A retry changes nothing.
    assert_eq!(verification(&hubs, &first, &shared), request);
    let again = tickets::load(&conn, &request).unwrap().unwrap();
    assert_eq!(again.version, ticket.version);

    let mut changed = shared.clone();
    changed.key.hash = "d".repeat(64).parse().unwrap();
    assert_eq!(verification(&hubs, &second, &changed), request);
    let ticket = tickets::load(&conn, &request).unwrap().unwrap();
    let hashes: Vec<_> = ticket.metadata["baseline_verification"]["checks"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|check| check["key"]["check"] == "unit:failure")
        .map(|check| check["key"]["hash"].clone())
        .collect();
    assert_eq!(
        hashes,
        [shared.key.hash.as_str(), changed.key.hash.as_str()]
    );
    // The one command still names the check once.
    assert!(
        ticket
            .body
            .contains("`ignite test --rerun unit:failure unit:other`"),
        "{}",
        ticket.body
    );
}

/// A worker who already claimed a request runs the checks it lists, so another landing's new
/// failure gets a request of its own, while the same check with the same inputs is not run twice.
/// Another platform's failure never joins.
#[test]
fn a_claimed_request_takes_only_the_checks_it_already_lists() {
    let (hubs, first, shared) = setup("baseline-claimed");
    let second = second_landing(&hubs);
    let request = verification(&hubs, &first, &shared);
    let mut mac = shared.clone();
    mac.key.platform = Some(ignite_core::config::Os::Macos);
    assert_ne!(verification(&hubs, &second, &mac), request);

    let conn = hubs.db();
    conn.execute(
        "UPDATE tickets SET status = 'in_progress', machine = 'm-1' WHERE id = ?1",
        [&request],
    )
    .unwrap();
    let mut other = shared.clone();
    other.key.check = "unit:other".parse().unwrap();
    let filed = verification(&hubs, &second, &other);
    assert_ne!(filed, request);
    conn.execute(
        "UPDATE tickets SET status = 'closed' WHERE id = ?1",
        [&filed],
    )
    .unwrap();
    assert_eq!(verification(&hubs, &second, &shared), request);
}

/// On December 24 two landings reported one check at one commit with different input hashes. The
/// first one's request was already claimed, so the second got a request of its own, and two
/// workers built the same tests. One fleet run at that commit now answers both. The landing whose
/// hash the run does not have compares the check again, and only the repair excuses it.
#[test]
fn two_hashes_of_one_check_at_one_commit_share_a_claimed_request() {
    let (hubs, first, shared) = setup("baseline-two-hashes");
    let second = second_landing(&hubs);
    let request = verification(&hubs, &first, &shared);
    let mut conn = hubs.db();
    conn.execute(
        "UPDATE tickets SET status = 'in_progress', machine = 'm-1' WHERE id = ?1",
        [&request],
    )
    .unwrap();
    let mut other = shared.clone();
    other.key.hash = "d".repeat(64).parse().unwrap();
    assert_eq!(verification(&hubs, &second, &other), request);
    // The run that the worker was already asked for is enough.
    assert!(tickets::comments(&conn, &request).unwrap().is_empty());
    let filed: i64 = conn
        .query_row(
            "SELECT count(*) FROM tickets
             WHERE json_extract(metadata, '$.baseline_verification') IS NOT NULL",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(filed, 1);

    store_result(
        &mut conn,
        &shared,
        &request,
        shared.baseline.as_str(),
        Outcome::Fail,
    );
    assert!(matches!(
        send_report(&hubs, &first, &shared),
        BaselineResolution::Repair { .. }
    ));
    assert_eq!(verification(&hubs, &second, &other), request);

    // At another commit the check may read other inputs, so the claimed run does not answer it.
    let mut later = other.clone();
    later.baseline = advance_staging(&hubs);
    let third = hubs.create("A third cloud landing", None);
    let third = hubs.session_as(&third, "cse_1234567890abcdefghijKLMN");
    let claim = hubs.cloud("POST", "/claim", Some(&third.work), br#"{"tree":"third"}"#);
    assert_eq!(claim.status, 200, "{}", claim.text());
    later.key.hash = "e".repeat(64).parse().unwrap();
    assert_ne!(verification(&hubs, &third, &later), request);
}

/// A tip round, or a fleet landing's comparison, that already ran the check on `staging` with the
/// same inputs answers without a request. A worker's own run in some other ticket's tree does not.
#[test]
fn a_fleet_verdict_with_the_same_inputs_answers_without_a_request() {
    use ignite_core::protocol::hub::{
        ComparedCheck, ComparisonRequest, ComparisonStep,
    };
    use ignite_store::hub::staging_comparisons::{self, Place};
    for (name, verb, outcome) in [
        ("tip-fail", "tip", Outcome::Fail),
        ("tip-pass", "tip", Outcome::Pass),
        ("compared", "land", Outcome::Fail),
        ("land-alone", "land", Outcome::Fail),
        ("own-run", "test", Outcome::Fail),
    ] {
        let (hubs, tokens, report) = setup(&format!("baseline-known-{name}"));
        let mut conn = hubs.db();
        let other = hubs.create("Another ticket", None);
        let commit = report.baseline.as_str();
        store_result(&mut conn, &report, &other, commit, outcome);
        conn.execute("UPDATE records SET verb = ?1", [verb]).unwrap();
        if name == "compared" {
            let ask = |step| ComparisonRequest {
                ticket: other.parse().unwrap(),
                os: ignite_core::config::Os::Linux,
                step,
            };
            let checks = vec![report.key.check.clone()];
            let begin = ComparisonStep::Begin {
                commit: report.baseline.clone(),
                checks: checks.clone(),
            };
            staging_comparisons::answer(&mut conn, Place::Fleet, &ask(begin), now()).unwrap();
            let verdict = ComparedCheck {
                check: report.key.check.clone(),
                outcome: Outcome::Fail,
                failed_key: Some(report.key.clone()),
                platform: report.key.platform,
                inputs: Vec::new(),
                output: String::new(),
            };
            let end = ComparisonStep::End {
                commit: report.baseline.clone(),
                checks,
                verdicts: vec![verdict],
            };
            staging_comparisons::answer(&mut conn, Place::Fleet, &ask(end), now()).unwrap();
        }
        let answer = send_report(&hubs, &tokens, &report);
        let expected = match name {
            "tip-pass" => matches!(answer, BaselineResolution::Passed),
            "tip-fail" | "compared" => matches!(answer, BaselineResolution::Repair { .. }),
            _ => matches!(answer, BaselineResolution::Verification { .. }),
        };
        assert!(expected, "{name}: {answer:?}");
    }
}

/// A landing whose gate ran before `staging` moved doesn't move a shared request back to its
/// older commit, and the request says where that landing's hashes come from.
#[test]
fn a_superseded_report_leaves_a_shared_request_at_the_newer_commit() {
    let (hubs, first, mut newer) = setup("baseline-shared-superseded");
    let second = second_landing(&hubs);
    let mut older = newer.clone();
    older.key.check = "unit:older".parse().unwrap();
    older.superseded = true;
    newer.baseline = advance_staging(&hubs);
    let request = verification(&hubs, &first, &newer);
    for _ in 0..2 {
        assert_eq!(verification(&hubs, &second, &older), request);
        let ticket = tickets::load(&hubs.db(), &request).unwrap().unwrap();
        let stored = &ticket.metadata["baseline_verification"];
        assert_eq!(stored["baseline"], serde_json::json!(newer.baseline));
        assert_eq!(stored["checks"][0]["hashed_at"], serde_json::Value::Null);
        assert_eq!(
            stored["checks"][1]["hashed_at"],
            serde_json::json!(older.baseline)
        );
    }
}

/// A cloud session asks as its own ticket's landing, whatever its request says, and reads what
/// other cloud landings found. A fleet machine's comparison is not mixed with theirs.
#[test]
fn cloud_landings_share_their_comparisons_under_their_own_tickets() {
    use ignite_core::protocol::hub::{ComparisonReply, ComparisonRequest, ComparisonStep};
    let (hubs, tokens, report) = setup("comparisons");
    let check = report.key.check.clone();
    let send = |tokens: &Tokens, step| -> ComparisonReply {
        let request = ComparisonRequest {
            ticket: "Tother".parse().unwrap(),
            os: ignite_core::config::Os::Linux,
            step,
        };
        let body = serde_json::to_vec(&request).unwrap();
        let reply = hubs.cloud("POST", "/comparisons", Some(&tokens.work), &body);
        assert_eq!(reply.status, 200, "{}", reply.text());
        serde_json::from_slice(&reply.body).unwrap()
    };
    let begin = || ComparisonStep::Begin {
        commit: report.baseline.clone(),
        checks: vec![check.clone()],
    };
    assert_eq!(send(&tokens, begin()).checks.len(), 1);

    let ticket = hubs.create("Another cloud landing", None);
    let other = hubs.session(&ticket);
    assert!(send(&other, begin()).checks.is_empty());
    let look = ComparisonStep::Look {
        checks: vec![check.clone()],
    };
    let known = send(&other, look).checks;
    assert_eq!(known[0].runs.len(), 1);
    assert_eq!(known[0].runs[0].ticket.as_str(), tokens.ticket);
    let places: Vec<String> = hubs
        .db()
        .prepare("SELECT place FROM staging_comparisons")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(places, ["cloud"]);
}
