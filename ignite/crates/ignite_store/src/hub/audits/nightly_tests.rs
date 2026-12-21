use super::nightly;
use crate::hub::open_in_memory;
use ignite_core::time::Timestamp;
use rusqlite::{Connection, params};

fn at() -> Timestamp {
    Timestamp::parse("2026-12-13T14:00:00.000Z").unwrap()
}

/// One allocation that expired an hour before `at()`, held by ticket `ticket`, with runs
/// `(cpu_s, outcome)`; an outcome of `None` is a run that ended without a result.
fn night(
    db: &Connection,
    family: &str,
    matrix: bool,
    limit_s: f64,
    ticket: Option<&str>,
    runs: &[(f64, Option<&str>)],
) {
    let spent: f64 = runs.iter().map(|r| r.0).sum();
    db.execute(
        "INSERT INTO audit_nights(night,family,commit_sha,expires,ticket,limit_s,spent_s,matrix)
         VALUES ('2026-12-12',?1,'pinned',?2,?3,?4,?5,?6)",
        params![
            family,
            at().plus_seconds(-3600.).to_string(),
            ticket,
            limit_s,
            spent,
            matrix
        ],
    )
    .unwrap();
    for (cpu_s, outcome) in runs {
        db.execute(
            "INSERT INTO audit_runs(machine,assigned_at,commit_sha,lane,family,ticket,finished_at,cpu_s,outcome)
             VALUES ('m','x','pinned',0,?1,?2,'y',?3,?4)",
            params![family, ticket, cpu_s, outcome],
        )
        .unwrap();
    }
}

#[test]
fn every_expired_night_reports_its_figures_and_only_the_short_ones_are_shortfalls() {
    let db = open_in_memory().unwrap();
    night(
        &db,
        "full",
        true,
        7200.,
        Some("W1"),
        &[(315., Some("pass"))],
    );
    night(
        &db,
        "random",
        false,
        10_000.,
        Some("W2"),
        &[(5000., Some("pass")), (3000., Some("fail")), (900., None)],
    );
    night(
        &db,
        "novel",
        false,
        10_000.,
        Some("W3"),
        &[(9000., Some("pass"))],
    );
    night(&db, "trace", false, 5000., Some("W4"), &[(400., None)]);
    night(&db, "seeds", false, 5000., None, &[]);
    let all = nightly::expired(&db, at()).unwrap();
    let verdicts: Vec<_> = all
        .iter()
        .map(|n| (n.family.as_str(), n.verdict()))
        .collect();
    assert_eq!(
        verdicts,
        [
            ("full", "matrix passed".to_owned()),
            ("novel", "exploration complete".to_owned()),
            (
                "random",
                "exploration shortfall: 2000 CPU seconds left unexecuted, more than one batch's 1800"
                    .to_owned()
            ),
            (
                "seeds",
                "exploration shortfall: 5000 CPU seconds left unexecuted, more than one batch's 1800"
                    .to_owned()
            ),
            (
                "trace",
                "exploration shortfall: 5000 CPU seconds left unexecuted, more than one batch's 1800"
                    .to_owned()
            ),
        ]
    );
    let random = &all[2];
    assert_eq!((random.batches, random.failed, random.empty), (2, 1, 1));
    assert!((random.executed_s - 8000.).abs() < 1e-8);
    assert!((random.spent_s - 8900.).abs() < 1e-8);
    assert!((random.empty_s - 900.).abs() < 1e-8);
    let short: Vec<_> = nightly::shortfalls(&db, at())
        .unwrap()
        .into_iter()
        .map(|n| n.family)
        .collect();
    assert_eq!(short, ["random", "seeds", "trace"]);
    assert!(
        nightly::expired(&db, at().plus_seconds(86_400.))
            .unwrap()
            .is_empty()
    );
}

#[test]
fn a_matrix_whose_runs_all_lacked_a_result_is_short() {
    let db = open_in_memory().unwrap();
    night(&db, "full", true, 7200., Some("W1"), &[(100., None)]);
    let all = nightly::expired(&db, at()).unwrap();
    assert_eq!(
        all[0].verdict(),
        "matrix shortfall: no run ended with a result"
    );
    assert!(all[0].is_short());
}

#[test]
fn matrix_verdicts_distinguish_failure_shortfall_pass_and_recovery() {
    let db = open_in_memory().unwrap();
    night(
        &db,
        "failed",
        true,
        7200.,
        Some("W1"),
        &[(7631., Some("fail"))],
    );
    night(&db, "missing", true, 7200., Some("W2"), &[]);
    night(
        &db,
        "passed",
        true,
        7200.,
        Some("W3"),
        &[(315., Some("pass"))],
    );
    night(
        &db,
        "recovered",
        true,
        7200.,
        Some("W4"),
        &[(400., Some("fail")), (315., Some("pass"))],
    );
    let all = nightly::expired(&db, at()).unwrap();
    let verdicts: Vec<_> = all
        .iter()
        .map(|n| (n.family.as_str(), n.verdict()))
        .collect();
    assert_eq!(
        verdicts,
        [
            ("failed", "matrix failed: 1 failed result".to_owned()),
            (
                "missing",
                "matrix shortfall: no run ended with a result".to_owned()
            ),
            ("passed", "matrix passed".to_owned()),
            (
                "recovered",
                "matrix passed after 1 failed result".to_owned()
            ),
        ]
    );
    assert!((all[0].spent_s - 7631.).abs() < 1e-8);
    assert!((all[0].executed_s - 7631.).abs() < 1e-8);
    assert_eq!((all[0].batches, all[0].passed, all[0].failed), (1, 0, 1));
    assert!((all[3].spent_s - 715.).abs() < 1e-8);
    assert!((all[3].executed_s - 715.).abs() < 1e-8);
    assert_eq!((all[3].batches, all[3].passed, all[3].failed), (2, 1, 1));
    let short: Vec<_> = nightly::shortfalls(&db, at())
        .unwrap()
        .into_iter()
        .map(|n| n.family)
        .collect();
    assert_eq!(short, ["missing"]);
}

/// A family whose checks hold a shared resource runs one command at a time, so one session
/// can spend at most one core for the night after it starts. Its allowance is capped there,
/// and the other families keep the shares they would have had.
#[test]
fn a_family_that_runs_one_command_at_a_time_is_allowed_one_core_for_the_night() {
    let t = super::tests::start();
    let limits = |serial: &[&str]| {
        let db = super::tests::setup();
        let serial = serial.iter().map(|s| (*s).to_owned()).collect();
        nightly::offers(&db, t, -480, &serial)
            .unwrap()
            .into_iter()
            .map(|o| (o.family, o.cpu_s))
            .collect::<std::collections::BTreeMap<_, _>>()
    };
    let free = limits(&[]);
    let capped = limits(&["random"]);
    assert!(free["random"] > 28_800.);
    assert!((capped["random"] - 28_800.).abs() < 1e-6);
    for family in ["novel", "trace", "seeds"] {
        assert!((capped[family] - free[family]).abs() < 1e-6, "{family}");
    }
}

/// A night is filed with the commit promoted last, and its session runs for hours while
/// `master` moves on. Each exploration batch runs at the commit promoted last when it starts,
/// so a failure it finds is one a worker can still reproduce.
#[test]
fn an_exploration_batch_runs_at_the_commit_promoted_last() {
    use ignite_core::explore::AuditRequest;
    use ignite_core::ids::{Commit, TicketId};

    let mut db = super::tests::setup();
    let t = super::tests::start();
    let offers = nightly::offers(&db, t, -480, &std::collections::BTreeSet::new()).unwrap();
    let filed_with = offers[0].commit.clone();
    let ticket = TicketId::new("W1234").unwrap();
    nightly::mark(&db, &offers[0], &ticket).unwrap();
    let newer = Commit::new("b".repeat(40)).unwrap();
    db.execute(
        "INSERT INTO promoted_commits(commit_sha,prefix_sha,promoted_at) VALUES(?1,?1,?2)",
        params![newer.as_str(), t.plus_seconds(3600.).to_string()],
    )
    .unwrap();
    let request = AuditRequest::Nightly { ticket };
    let job = super::work(&mut db, "host", &request, t.plus_seconds(5400.))
        .unwrap()
        .assigned
        .unwrap();
    assert_ne!(job.commit.as_str(), filed_with);
    assert_eq!(job.commit, newer);
    let recorded: String = db
        .query_row(
            "SELECT commit_sha FROM audit_runs WHERE id=?1",
            [job.id],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(recorded, newer.as_str());
}
