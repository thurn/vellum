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
}
