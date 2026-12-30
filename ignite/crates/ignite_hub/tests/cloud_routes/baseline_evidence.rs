use super::*;

/// The first report needs staging. While no result exists, even an unavailable remote
/// must not hold up a poll for a request the hub already knows about.
#[test]
fn a_pending_verification_answers_without_fetching_staging() {
    let (hubs, tokens, mut report) = setup("baseline-poll-offline");
    let requested = send_report(&hubs, &tokens, &report);
    let BaselineResolution::Verification { ticket } = &requested else {
        panic!("expected a verification request");
    };
    report.waiting = Some(ticket.clone());
    git(
        &hubs.dir.join("checkout"),
        &["remote", "set-url", "origin", "../missing"],
    );
    assert_eq!(send_report(&hubs, &tokens, &report), requested);
}

/// A tip round, or a fleet landing's comparison, that already ran the check on `staging` with the
/// same inputs answers without a request. A worker's own run in some other ticket's tree does not.
#[test]
fn a_fleet_verdict_with_the_same_inputs_answers_without_a_request() {
    use ignite_core::protocol::hub::{ComparedCheck, ComparisonRequest, ComparisonStep};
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
        conn.execute("UPDATE records SET verb = ?1", [verb])
            .unwrap();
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
                express: None,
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

/// `landing` can learn that the fleet ran the check of `ran` to verify it, so it does not report an
/// older failure again. The run is not listed as a pass that would blame the landing's change.
fn assert_learns_of(hubs: &Hubs, landing: &Tokens, ran: &BaselineFailure, outcome: Outcome) {
    use ignite_core::protocol::hub::{ComparisonReply, ComparisonRequest, ComparisonStep};
    let look = ComparisonRequest {
        ticket: landing.ticket.parse().unwrap(),
        os: ignite_core::config::Os::Linux,
        step: ComparisonStep::Look {
            checks: vec![ran.key.check.clone()],
        },
    };
    let body = serde_json::to_vec(&look).unwrap();
    let reply = hubs.cloud("POST", "/comparisons", Some(&landing.work), &body);
    assert_eq!(reply.status, 200, "{}", reply.text());
    let known: ComparisonReply = serde_json::from_slice(&reply.body).unwrap();
    let run = &known.checks[0].verified[0];
    assert_eq!(
        (&run.commit, &run.hash, run.outcome),
        (&ran.baseline, &ran.key.hash, outcome)
    );
    assert!(known.checks[0].passes.is_empty());
}

/// A second landing can use a closed request's answer even if the fleet ran after the
/// comparison. Only the inputs the fleet actually ran can pass the check or file a repair.
#[test]
fn a_newer_fleet_run_answers_a_repeated_comparison_after_the_request_closes() {
    for outcome in [Outcome::Pass, Outcome::Fail] {
        let (hubs, first, mut old) = setup(&format!("baseline-newer-{outcome:?}"));
        let second = second_landing(&hubs);
        let request = verification(&hubs, &first, &old);
        let mut ran = old.clone();
        ran.baseline = advance_staging(&hubs);
        ran.key.hash = "c".repeat(64).parse().unwrap();
        let mut conn = hubs.db();
        store_result(&mut conn, &ran, &request, ran.baseline.as_str(), outcome);

        let mut question = old.clone();
        question.waiting = Some(request.parse().unwrap());
        let moved = BaselineResolution::Moved {
            tip: ran.baseline.clone(),
        };
        assert_eq!(send_report(&hubs, &first, &question), moved);
        assert!(tips::open_regressions(&conn).unwrap().is_empty());
        conn.execute(
            "UPDATE tickets SET status = 'closed', closed_at = ?2 WHERE id = ?1",
            params![request, now().to_string()],
        )
        .unwrap();
        old.superseded = true;
        old.candidate_hash = "d".repeat(64).parse().unwrap();
        assert_eq!(send_report(&hubs, &second, &old), moved);
        assert_learns_of(&hubs, &second, &ran, outcome);

        let staging = ignite_hub::staging_landings::StagingRepo {
            repo: hubs.dir.join("checkout"),
            remote: "origin".to_owned(),
            staging: "staging".to_owned(),
            master: "main".to_owned(),
            test_paths: Vec::new(),
            release: None,
        };
        ignite_hub::upkeep::Upkeep::new(None)
            .unwrap()
            .with_staging(staging)
            .pass(&mut conn, now())
            .unwrap();
        let verified = tickets::load(&conn, &request).unwrap().unwrap();
        let filed = &verified.metadata["baseline_verification"]["checks"][0]["repair"];
        let answer = send_report(&hubs, &first, &ran);
        if outcome == Outcome::Fail {
            let BaselineResolution::Repair { ticket } = &answer else {
                panic!("expected a repair, got {answer:?}");
            };
            assert_eq!(filed, ticket.as_str());
            let repair = tickets::load(&conn, ticket.as_str()).unwrap().unwrap();
            assert!(
                repair.body.contains(ran.key.hash.as_str()),
                "{}",
                repair.body
            );
            assert!(
                repair.body.contains(ran.baseline.as_str()),
                "{}",
                repair.body
            );
        } else {
            assert!(filed.is_null());
            assert_eq!(answer, BaselineResolution::Passed);
        }
        ran.baseline = advance_staging(&hubs);
        ran.candidate_hash = old.candidate_hash.clone();
        assert_eq!(send_report(&hubs, &second, &ran), answer);
        assert_eq!(
            send_report(&hubs, &second, &old),
            BaselineResolution::Moved {
                tip: ran.baseline.clone()
            }
        );
        let requests: i64 = conn
            .query_row(
                "SELECT count(*) FROM tickets
                 WHERE metadata ->> '$.baseline_verification' IS NOT NULL",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(requests, 1);
        assert_eq!(
            tips::open_regressions(&conn).unwrap().len(),
            usize::from(outcome == Outcome::Fail)
        );

        let mut different = old.clone();
        different.key.hash = "e".repeat(64).parse().unwrap();
        assert_ne!(verification(&hubs, &second, &different), request);
        different.key = old.key.clone();
        different.key.platform = None;
        assert_ne!(verification(&hubs, &second, &different), request);
    }
}

#[test]
fn a_late_tip_failure_ends_the_wait_but_only_the_same_inputs_get_a_repair() {
    let (hubs, tokens, mut report) = setup("late-tip-failure");
    let request = verification(&hubs, &tokens, &report);
    let other = hubs.create("Another ticket", None);
    let mut conn = hubs.db();
    store_result(
        &mut conn,
        &report,
        &other,
        report.baseline.as_str(),
        Outcome::Fail,
    );
    conn.execute("UPDATE records SET verb = 'tip' WHERE ticket = ?1", [other])
        .unwrap();
    let tip = advance_staging(&hubs);
    // The same report, repeated by a landing that reuses the older comparison, gets no repair, so
    // the hub also tells landings not to reuse it.
    assert!(!told_superseded(&hubs, &mut conn, &tokens, &report, "c"));
    assert!(told_superseded(&hubs, &mut conn, &tokens, &report, "a"));
    report.superseded = true;
    assert_eq!(
        send_report(&hubs, &tokens, &report),
        BaselineResolution::Moved { tip: tip.clone() }
    );
    report.superseded = false;
    report.waiting = Some(request.parse().unwrap());
    assert_eq!(
        send_report(&hubs, &tokens, &report),
        BaselineResolution::Moved { tip: tip.clone() }
    );
    assert!(tips::open_regressions(&conn).unwrap().is_empty());
    report.waiting = None;
    report.baseline = tip;
    let mut changed = report.clone();
    changed.key.hash = "c".repeat(64).parse().unwrap();
    assert!(matches!(
        send_report(&hubs, &tokens, &changed),
        BaselineResolution::Verification { .. }
    ));
    assert!(matches!(
        send_report(&hubs, &tokens, &report),
        BaselineResolution::Repair { .. }
    ));
}

/// Stores a container's comparison that failed at the commit of `report` on inputs that hash to
/// `digit` repeated. Returns whether `landing` is told that the fleet superseded it.
fn told_superseded(
    hubs: &Hubs,
    conn: &mut Connection,
    landing: &Tokens,
    report: &BaselineFailure,
    digit: &str,
) -> bool {
    use ignite_core::protocol::hub::{
        ComparedCheck, ComparisonReply, ComparisonRequest, ComparisonStep, ResultKey,
    };
    use ignite_store::hub::staging_comparisons::{self, Place};
    let check = report.key.check.clone();
    let checks = vec![check.clone()];
    let ask = |step| ComparisonRequest {
        ticket: "Tcompared".parse().unwrap(),
        os: ignite_core::config::Os::Linux,
        step,
    };
    let begin = ComparisonStep::Begin {
        commit: report.baseline.clone(),
        checks: checks.clone(),
    };
    let verdict = ComparedCheck {
        express: None,
        check,
        outcome: Outcome::Fail,
        failed_key: Some(ResultKey {
            hash: digit.repeat(64).parse().unwrap(),
            ..report.key.clone()
        }),
        platform: report.key.platform,
        inputs: vec!["a.txt".to_owned()],
        output: String::new(),
    };
    let end = ComparisonStep::End {
        commit: report.baseline.clone(),
        checks: checks.clone(),
        verdicts: vec![verdict],
    };
    conn.execute("DELETE FROM staging_comparisons", []).unwrap();
    for step in [begin, end] {
        staging_comparisons::answer(conn, Place::Cloud, &ask(step), now()).unwrap();
    }
    let body = serde_json::to_vec(&ask(ComparisonStep::Look { checks })).unwrap();
    let reply = hubs.cloud("POST", "/comparisons", Some(&landing.work), &body);
    assert_eq!(reply.status, 200, "{}", reply.text());
    let known: ComparisonReply = serde_json::from_slice(&reply.body).unwrap();
    known.checks[0].runs[0].superseded
}
