use super::*;

const T: &str = "2026-12-23T20:00:00.000Z";

fn commit(digit: char) -> Commit {
    digit.to_string().repeat(40).parse().unwrap()
}

fn ask(conn: &mut Connection, ticket: &str, step: ComparisonStep, at: f64) -> Vec<KnownCheck> {
    ask_at(conn, Place::Cloud, ticket, step, at)
}

fn ask_at(
    conn: &mut Connection,
    place: Place,
    ticket: &str,
    step: ComparisonStep,
    at: f64,
) -> Vec<KnownCheck> {
    let request = ComparisonRequest {
        ticket: ticket.parse().unwrap(),
        os: Os::Linux,
        step,
    };
    let now = T.parse::<Timestamp>().unwrap().plus_seconds(at);
    answer(conn, place, &request, now).unwrap().checks
}

fn check() -> CheckName {
    "unit:a".parse().unwrap()
}

fn begin(digit: char) -> ComparisonStep {
    ComparisonStep::Begin {
        commit: commit(digit),
        checks: vec![check()],
    }
}

fn look() -> ComparisonStep {
    ComparisonStep::Look {
        checks: vec![check()],
    }
}

fn verdict(outcome: Outcome) -> ComparedCheck {
    ComparedCheck {
        express: None,
        check: check(),
        outcome,
        failed_key: None,
        platform: None,
        inputs: vec!["a.txt".to_owned()],
        output: String::new(),
    }
}

fn end_with(digit: char, verdicts: Vec<ComparedCheck>) -> ComparisonStep {
    ComparisonStep::End {
        commit: commit(digit),
        checks: vec![check()],
        verdicts,
    }
}

#[test]
fn one_landing_compares_a_check_at_a_commit_and_the_others_read_its_verdict() {
    let mut conn = crate::hub::open_in_memory().unwrap();
    assert_eq!(ask(&mut conn, "T1", begin('a'), 0.0).len(), 1);
    assert!(ask(&mut conn, "T2", begin('a'), 1.0).is_empty());
    // Another commit is another comparison, and a fleet machine makes its own.
    assert_eq!(ask(&mut conn, "T2", begin('b'), 1.0).len(), 1);
    assert_eq!(
        ask_at(&mut conn, Place::Fleet, "T3", begin('a'), 1.0).len(),
        1
    );
    let running = ask(&mut conn, "T2", look(), 2.0);
    assert!(running[0].runs.iter().all(|run| run.verdict.is_none()));

    // Only the landing that compares it can end it.
    let failed = vec![verdict(Outcome::Fail)];
    ask(&mut conn, "T2", end_with('a', failed.clone()), 3.0);
    assert_eq!(ask(&mut conn, "T2", look(), 4.0), running);
    ask(&mut conn, "T1", end_with('a', failed.clone()), 5.0);

    let known = ask(&mut conn, "T2", look(), 6.0);
    let run = known[0].runs.iter().find(|run| run.commit == commit('a'));
    assert_eq!(run.unwrap().verdict.as_ref(), Some(&failed[0]));
    assert!(ask(&mut conn, "T2", begin('a'), 7.0).is_empty());
    let fleet = ask_at(&mut conn, Place::Fleet, "T4", look(), 8.0);
    assert_eq!(fleet[0].runs.len(), 1);
    assert_eq!(fleet[0].runs[0].verdict, None);
}

#[test]
fn a_comparison_without_an_answer_or_whose_machine_is_gone_can_begin_again() {
    let mut conn = crate::hub::open_in_memory().unwrap();
    for unanswered in [Vec::new(), vec![verdict(Outcome::Incomplete)]] {
        assert_eq!(ask(&mut conn, "T1", begin('a'), 0.0).len(), 1);
        ask(&mut conn, "T1", end_with('a', unanswered), 1.0);
        assert!(ask(&mut conn, "T2", look(), 2.0)[0].runs.is_empty());
    }
    assert_eq!(ask(&mut conn, "T1", begin('a'), 0.0).len(), 1);
    assert_eq!(ask(&mut conn, "T1", begin('a'), 1.0).len(), 1);
    let later = RUNNING_S + 2.0;
    assert!(ask(&mut conn, "T2", look(), later)[0].runs.is_empty());
    assert_eq!(ask(&mut conn, "T2", begin('a'), later).len(), 1);
}

#[test]
fn a_look_names_the_open_regression_and_every_commit_its_ticket_landed() {
    let mut conn = crate::hub::open_in_memory().unwrap();
    conn.execute(
        "INSERT INTO tickets (id, title, status, created_at, created_by, updated_at, version,
                              landed)
         VALUES ('T9', 'Regression', 'open', 'x', 't', 'x', 0, ?1)",
        [format!(r#"{{"commits":["{}"]}}"#, commit('c'))],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO regressions (check_name, ticket, first_bad, last_good, state)
         VALUES ('unit:a', 'T9', ?1, ?1, 'reopened')",
        [commit('a').as_str()],
    )
    .unwrap();
    let known = ask(&mut conn, "T1", look(), 0.0);
    assert_eq!(
        known[0].regression,
        Some(KnownRegression {
            ticket: "T9".parse().unwrap(),
            fails_at: commit('a'),
            failures: Vec::new(),
            repairs: vec![commit('c')],
        })
    );
    conn.execute("UPDATE tickets SET status = 'closed'", [])
        .unwrap();
    assert_eq!(ask(&mut conn, "T1", look(), 0.0)[0].regression, None);
}

/// Stores a result of the check from `machine`, in a run of `class` at `at_commit` or for `ticket`.
fn ran(conn: &Connection, id: i64, outcome: &str, machine: &str, class: &str, of: &str, at: f64) {
    let at = T.parse::<Timestamp>().unwrap().plus_seconds(at).to_string();
    let (at_commit, ticket) = if class == "land" {
        (None, Some(of))
    } else {
        (Some(of), None)
    };
    conn.execute(
        "INSERT INTO records (id, machine, ticket, verb, class, queued_s, wall_s, cpu_s, peak_mb,
                              commit_sha, ignite, at)
         VALUES (?1, ?2, ?3, ?4, ?4, 0, 0, 0, 0, ?5, 'x', ?6)",
        params![id, machine, ticket, class, at_commit, at],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO results (check_name, hash, outcome, machine, record, at, last_lookup)
         VALUES ('unit:a', ?1, ?2, ?3, ?1, ?4, ?4)",
        params![id, outcome, machine, at],
    )
    .unwrap();
}

/// A fleet landing's comparison, a tip round, a tip's recorded failure and a verification each
/// show that the check of an open regression still fails. A container's failure, an agent's own
/// run, a failure of another operating system and an old one do not.
#[test]
fn a_look_lists_where_the_fleet_saw_a_regression_fail_in_the_last_day() {
    let mut conn = crate::hub::open_in_memory().unwrap();
    conn.execute_batch(&format!(
        r#"INSERT INTO tickets (id, title, status, created_at, created_by, updated_at, version,
                                metadata)
           VALUES ('T9', 'Regression', 'open', 'x', 't', 'x', 0, '{{}}'),
                  ('T8', 'Verify', 'open', 'x', 'ignite-upkeep', 'x', 0,
                   '{{"{VERIFICATION_KEY}": {{}}}}');
           INSERT INTO regressions (check_name, ticket, first_bad, last_good, state)
           VALUES ('unit:a', 'T9', '{a}', '{a}', 'reopened');"#,
        a = commit('a')
    ))
    .unwrap();
    let sha = |digit| commit(digit).to_string();
    ran(&conn, 1, "fail", "m-1", "tip", &sha('1'), -90_000.0);
    ran(&conn, 2, "fail", "m-1", "tip", &sha('2'), 10.0);
    ran(&conn, 3, "fail", "m-1", "agent", &sha('3'), 20.0);
    ran(&conn, 4, "fail", "cloud-1", "tip", &sha('4'), 30.0);
    ran(&conn, 5, "fail", "m-1", "agent", &sha('5'), 40.0);
    conn.execute(
        "UPDATE records SET verb = 'test', family = 'unit', ticket = 'T8' WHERE id = 5",
        [],
    )
    .unwrap();
    // A verification counts only with a hash that can be read.
    conn.execute(
        "UPDATE results SET hash = ?1 WHERE record = 5",
        ["5".repeat(64)],
    )
    .unwrap();
    let at = T.parse::<Timestamp>().unwrap().plus_seconds(50.0);
    for (digit, platform) in [('6', "linux"), ('7', "macos")] {
        let key = format!(r#"[{{"check":"unit:a","hash":"x","platform":"{platform}"}}]"#);
        conn.execute(
            "INSERT INTO tips (commit_sha, seen, state, observed_failures)
             VALUES (?1, ?2, 'failed', ?3)",
            params![sha(digit), at.to_string(), key],
        )
        .unwrap();
    }
    for (place, digit, at) in [(Place::Cloud, '8', 60.0), (Place::Fleet, '9', 70.0)] {
        ask_at(&mut conn, place, "T1", begin(digit), at);
        let failed = end_with(digit, vec![verdict(Outcome::Fail)]);
        ask_at(&mut conn, place, "T1", failed, at);
    }

    let known = ask(&mut conn, "T2", look(), 100.0);
    let regression = known[0].regression.as_ref().unwrap();
    assert_eq!(regression.fails_at, commit('a'));
    assert_eq!(regression.failures, ['9', '6', '2', '5'].map(commit));
}

/// A tip round, the gate of a landed change and a comparison each show a pass on `staging`. An
/// agent's own run, the gate of a change that has not landed and an old pass do not, and a
/// container's pass says nothing to a fleet machine.
#[test]
fn a_look_lists_the_passes_on_staging_of_the_last_day() {
    let mut conn = crate::hub::open_in_memory().unwrap();
    let landed_at = T.parse::<Timestamp>().unwrap().plus_seconds(500.0);
    let landed = format!(
        r#"{{"commits":["{}","{}"],"gated_base":"{}"}}"#,
        commit('b'),
        commit('c'),
        commit('a')
    );
    for (id, landed) in [("T8", Some(landed)), ("T9", None)] {
        conn.execute(
            "INSERT INTO tickets (id, title, status, created_at, created_by, updated_at, version,
                                  landed, landed_at)
             VALUES (?1, 'x', 'open', 'x', 't', 'x', 0, ?2, ?3)",
            params![id, landed, landed.as_ref().map(|_| landed_at.to_string())],
        )
        .unwrap();
    }
    let digits = |d: char| commit(d).to_string();
    ran(&conn, 1, "pass", "m-1", "tip", &digits('1'), -90_000.0);
    ran(&conn, 2, "pass", "m-1", "tip", &digits('2'), 100.0);
    ran(&conn, 3, "pass", "m-1", "agent", &digits('3'), 110.0);
    ran(&conn, 4, "pass", "m-1", "land", "T8", 200.0);
    ran(&conn, 5, "pass", "m-1", "land", "T9", 210.0);
    ran(&conn, 6, "pass", "cloud-1", "tip", &digits('6'), 300.0);
    ask(&mut conn, "T1", begin('7'), 400.0);
    ask(
        &mut conn,
        "T1",
        end_with('7', vec![verdict(Outcome::Pass)]),
        401.0,
    );

    let seen = |known: &[KnownCheck]| -> Vec<Commit> {
        known[0].passes.iter().map(|p| p.commit.clone()).collect()
    };
    let cloud = ask(&mut conn, "T2", look(), 600.0);
    let all = ['7', '6', 'c', '2'].map(commit);
    assert_eq!(seen(&cloud), all);
    assert_eq!(cloud[0].passes[2].ran_on(), &commit('a'));
    assert!(!cloud[0].disputed);
    let fleet = ask_at(&mut conn, Place::Fleet, "T2", look(), 600.0);
    assert_eq!(seen(&fleet), all[2..]);
}

/// Any failure on `staging` in the last two hours, and an open regression, dispute the passes.
#[test]
fn a_recent_failure_on_staging_or_an_open_regression_disputes_the_passes() {
    let mut conn = crate::hub::open_in_memory().unwrap();
    let disputed = |conn: &mut Connection, at| ask(conn, "T2", look(), at)[0].disputed;
    ran(&conn, 1, "fail", "m-1", "agent", commit('1').as_str(), 0.0);
    assert!(!disputed(&mut conn, 1.0));
    ran(&conn, 2, "fail", "m-1", "tip", commit('1').as_str(), 0.0);
    assert!(disputed(&mut conn, 1.0));
    assert!(!disputed(&mut conn, DISPUTED_S + 1.0));

    let at = 10_000.0;
    ask_at(&mut conn, Place::Fleet, "T1", begin('a'), at);
    let failed = end_with('a', vec![verdict(Outcome::Fail)]);
    ask_at(&mut conn, Place::Fleet, "T1", failed, at);
    assert!(disputed(&mut conn, at + 1.0));
    assert!(!disputed(&mut conn, at + DISPUTED_S + 1.0));
}

#[test]
fn a_refusal_holds_for_its_ticket_until_that_ticket_compares_the_check() {
    let mut conn = crate::hub::open_in_memory().unwrap();
    let refused = |conn: &mut Connection, ticket| ask(conn, ticket, look(), 1.0)[0].refused;
    let refuse = ComparisonStep::Refuse {
        checks: vec![check()],
    };
    assert_eq!(ask(&mut conn, "T1", refuse, 0.0).len(), 1);
    assert!(refused(&mut conn, "T1"));
    assert!(!refused(&mut conn, "T2"));
    ask(&mut conn, "T1", begin('a'), 2.0);
    ask(&mut conn, "T1", end_with('a', Vec::new()), 3.0);
    assert!(refused(&mut conn, "T1"));
    ask(&mut conn, "T1", begin('a'), 4.0);
    ask(
        &mut conn,
        "T1",
        end_with('a', vec![verdict(Outcome::Pass)]),
        5.0,
    );
    assert!(!refused(&mut conn, "T1"));
}

/// A hub that holds a fleet failure with the key of a container's older failure files no repair
/// for the latter, so containers are told. Another hash or a pass says nothing about that failure,
/// and a fleet landing's comparison is never compared with itself.
#[test]
fn a_look_marks_a_containers_failure_that_the_fleet_saw_on_the_same_inputs() {
    let key = |digit: &str| ResultKey {
        check: check(),
        platform: None,
        hash: digit.repeat(64).parse().unwrap(),
    };
    let failed = |digit| ComparedCheck {
        express: None,
        failed_key: Some(key(digit)),
        ..verdict(Outcome::Fail)
    };
    for (outcome, hash, class, compares, expected) in [
        ("fail", "a", "tip", false, true),
        ("fail", "a", "land", true, true),
        ("fail", "a", "land", false, false),
        ("fail", "b", "tip", false, false),
        ("pass", "a", "tip", false, false),
    ] {
        let mut conn = crate::hub::open_in_memory().unwrap();
        ask(&mut conn, "T.1", begin('a'), 0.0);
        ask(&mut conn, "T.1", end_with('a', vec![failed("a")]), 1.0);
        if compares {
            let fleet = Place::Fleet;
            ask_at(&mut conn, fleet, "T.2", begin('a'), 2.0);
            let end = end_with('a', vec![failed("a")]);
            ask_at(&mut conn, fleet, "T.2", end, 3.0);
        }
        let of = commit('a');
        ran(&conn, 1, outcome, "m-1", class, of.as_str(), 4.0);
        conn.execute("UPDATE results SET hash = ?1", [hash.repeat(64)])
            .unwrap();
        let told = |place, conn: &mut Connection| {
            ask_at(conn, place, "T.3", look(), 5.0)[0]
                .runs
                .iter()
                .any(|run| run.superseded)
        };
        let case = format!("{outcome} {hash} {class}");
        assert_eq!(told(Place::Cloud, &mut conn), expected, "{case}");
        assert!(!told(Place::Fleet, &mut conn), "{case}");
    }
}
