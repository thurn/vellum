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
            repairs: vec![commit('c')],
        })
    );
    conn.execute("UPDATE tickets SET status = 'closed'", [])
        .unwrap();
    assert_eq!(ask(&mut conn, "T1", look(), 0.0)[0].regression, None);
}
