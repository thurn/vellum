//! Gate reports count commits separately from compile units and annotate missing measurements.

use super::*;
use ignite_core::protocol::builds::BuildReport;
use ignite_hub::routes::checks;

fn report(conn: &mut Connection, params: &[(&str, &str)]) -> Response {
    let request = Request {
        method: "GET".to_owned(),
        path: "/checks/builds".to_owned(),
        query: params
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
        writer: None,
        body: vec![],
        headers: vec![],
    };
    checks::handle(conn, &request, Timestamp::parse(NOW).unwrap()).unwrap()
}

#[test]
fn gate_builds_count_each_commit_once_and_sum_only_requested_compilations() {
    let mut conn = hub::open_in_memory().unwrap();
    for (commit, verb, class, product, days) in [
        ("a", "build", "land", "desktop", 2.0),
        ("a", "build", "land", "desktop", 1.0),
        ("b", "build", "land", "desktop", 1.0),
        ("c", "build", "land", "desktop", 1.0),
        ("d", "build", "land", "desktop", 3.0),
        ("e", "build", "land", "desktop", 0.0),
        ("f", "test", "land", "desktop", 1.0),
        ("g", "build", "agent", "desktop", 1.0),
        ("h", "build", "land", "other", 1.0),
        ("", "build", "land", "desktop", 1.0),
    ] {
        let id = seed_record(&conn, verb, class, Some(product), 8.0, days);
        conn.execute(
            "UPDATE records SET commit_sha=?1,build_reason='downstream-check' WHERE id=?2",
            rusqlite::params![commit, id],
        )
        .unwrap();
        if commit != "c" {
            seed_unit(&conn, id, "unrelated", "build", 4.0, 1);
            if commit != "b" {
                seed_unit(&conn, id, "engine", "build", 1.5, 1);
                seed_unit(&conn, id, "utils", "build", 0.5, 1);
                seed_unit(&conn, id, "engine", "test", 2.0, 1);
            }
        }
    }
    // Only the first four records qualify. The first two share a chain,
    // the third wins a timestamp tie, and the fourth lacks an operation.
    conn.execute(
        "UPDATE records SET operation_id = CASE commit_sha
             WHEN 'a' THEN 'shared' WHEN 'b' THEN 'selected' WHEN 'c' THEN '  '
             ELSE 'excluded' END",
        [],
    )
    .unwrap();
    let params = [
        ("product", "desktop"),
        ("since", "2026-12-07T15:24:00Z"),
        ("until", NOW),
        ("crate", "engine"),
        ("crate", "utils"),
    ];
    let response = report(&mut conn, &params);
    assert_eq!(response.status, 200);
    let report: BuildReport = serde_json::from_slice(&response.body).unwrap();
    assert_eq!(
        (
            report.gate_commits,
            report.gate_builds,
            report.builds_with_units
        ),
        (3, 4, 3)
    );
    assert_eq!(report.reasons.len(), 1);
    assert_eq!(report.reasons[0].builds, 4);
    assert_eq!(
        report.reasons[0].recent_operation_id.as_deref(),
        Some("selected")
    );
    assert!((report.reasons[0].cpu_s - 32.0).abs() < 1e-9);
    assert_eq!(report.crates.len(), 2);
    assert_eq!(report.crates[0].crate_name, "engine");
    assert!((report.crates[0].cpu_s - 3.0).abs() < 1e-9);
    assert_eq!(report.crates[1].crate_name, "utils");
    assert!((report.crates[1].cpu_s - 1.0).abs() < 1e-9);
    assert!(!report.truncated);
}

#[test]
fn a_legacy_report_needs_no_example() {
    let report: BuildReport =
        serde_json::from_str(r#"{"reasons":[{"reason":"recheck","builds":2,"cpu_s":4.5}]}"#)
            .unwrap();
    assert!(report.reasons[0].recent_operation_id.is_none());
    assert_eq!(report.reasons[0].builds, 2);
    assert!(
        !serde_json::to_string(&report)
            .unwrap()
            .contains("recent_operation_id")
    );
}

#[test]
fn build_examples_follow_the_window_and_keep_shared_operations_in_each_reason() {
    let mut conn = hub::open_in_memory().unwrap();
    let shared = "a53c5ffa-6c83-433a-bc85-34218baa0c40";
    for (reason, op, days) in [
        ("edited-package", Some(shared), 1.0),
        ("edited-package", None, 0.5),
        ("edited-package", Some("older"), 1.5),
        ("recheck", Some(shared), 0.5),
        ("recheck", Some("outside"), 0.0),
        ("other", None, 1.0),
    ] {
        let id = seed_record(&conn, "build", "land", Some("desktop"), 2.0, days);
        conn.execute(
            "UPDATE records SET commit_sha='a',build_reason=?1,operation_id=?2 WHERE id=?3",
            rusqlite::params![reason, op, id],
        )
        .unwrap();
    }
    let response = report(&mut conn, &[("product", "desktop"), ("until", NOW)]);
    let report: BuildReport = serde_json::from_slice(&response.body).unwrap();
    let costs = &report.reasons;
    assert_eq!(costs.len(), 3);
    assert_eq!(costs[0].reason, "edited-package");
    assert_eq!(costs[0].builds, 3);
    assert!((costs[0].cpu_s - 6.0).abs() < 1e-9);
    assert_eq!(costs[0].recent_operation_id.as_deref(), Some(shared));
    assert_eq!(costs[1].reason, "recheck");
    assert_eq!(costs[1].recent_operation_id.as_deref(), Some(shared));
    assert_eq!(costs[2].reason, "unattributed");
    assert!(costs[2].recent_operation_id.is_none());
}

#[test]
fn build_reports_reject_unbounded_or_ambiguous_requests() {
    let mut conn = hub::open_in_memory().unwrap();
    for params in [
        vec![],
        vec![("product", "")],
        vec![("family", "tests"), ("crate", "c")],
        vec![("product", "a"), ("family", "f")],
        vec![("product", "a"), ("since", "2025-11-01T00:00:00Z")],
        vec![("product", "a"), ("since", NOW), ("until", NOW)],
        vec![("product", "a"), ("since", "today")],
    ] {
        assert_eq!(report(&mut conn, &params).status, 400);
    }
    let mut params = vec![("product", "desktop")];
    params.extend(vec![("crate", "core"); 257]);
    assert_eq!(report(&mut conn, &params).status, 400);
}

#[test]
fn fleet_separates_both_kinds_of_repair_from_other_outcomes_and_includes_older_builds() {
    let conn = hub::open_in_memory().unwrap();
    for (seq, source, outcome) in [
        (2, "gate", "product"),
        (3, "regression", "test-only"),
        (4, "flaky", "product"),
        (5, "gate", "harness"),
        (6, "regression", "none"),
    ] {
        conn.execute("INSERT INTO check_fix_outcomes (close_seq,check_name,ticket,at,source,outcome) VALUES (?1,'gone:check','T',?2,?3,?4)",rusqlite::params![seq,NOW,source,outcome]).unwrap();
    }
    conn.execute(
        "INSERT INTO gate_fix_outcomes (close_seq,check_name,ticket,at,source,outcome)
         VALUES (1,'gone:check','T',?1,'gate','product')",
        [NOW],
    )
    .unwrap();
    seed_record(&conn, "build", "land", Some("desktop"), 3.5, 0.5);
    let id = seed_record(&conn, "build", "tip", Some("mobile"), 7.25, 1.5);
    conn.execute(
        "UPDATE records SET build_reason='tip-candidate' WHERE id=?1",
        [id],
    )
    .unwrap();
    let path = "/checks/part/outcomes";
    let html = text(&conn, path, &[]);
    assert!(html.contains(r#">Gate</th><td class="c-num">2</td><td class="c-num">0"#));
    assert!(html.contains(r#">Candidate</th><td class="c-num">0</td><td class="c-num">1"#));
    assert!(html.contains("tip-candidate") && html.contains("7.25"));
    assert!(html.contains("unattributed") && html.contains("3.50"));
    assert!(!text(&conn, path, &[("days", "1")]).contains("tip-candidate"));
}

/// A build a check command left out because the result cache answered its checks is reported
/// beside the builds made, by the reason it would have had, and priced at the mean CPU of the
/// same product's builds for that reason. A skip of a product with no such build costs zero,
/// and a skip never counts as a build.
#[test]
fn skipped_builds_are_counted_and_priced_at_the_products_mean_build() {
    let mut conn = hub::open_in_memory().unwrap();
    for (verb, product, reason, cpu_s) in [
        ("build", "desktop", "downstream-check", 10.0),
        ("build", "desktop", "downstream-check", 30.0),
        ("build", "desktop", "edited-package", 100.0),
        ("build-skipped", "desktop", "downstream-check", 0.0),
        ("build-skipped", "desktop", "downstream-check", 0.0),
        ("build-skipped", "desktop", "recheck", 0.0),
    ] {
        let id = seed_record(&conn, verb, "land", Some(product), cpu_s, 1.0);
        conn.execute(
            "UPDATE records SET commit_sha='a',build_reason=?1 WHERE id=?2",
            rusqlite::params![reason, id],
        )
        .unwrap();
    }
    let response = report(&mut conn, &[("product", "desktop"), ("until", NOW)]);
    assert_eq!(response.status, 200);
    let report: BuildReport = serde_json::from_slice(&response.body).unwrap();
    let builds: u32 = report.reasons.iter().map(|r| r.builds).sum();
    assert_eq!(builds, 3);
    let skipped: Vec<_> = report
        .skipped
        .iter()
        .map(|s| (s.reason.as_str(), s.builds, s.cpu_s))
        .collect();
    assert_eq!(
        skipped,
        [("downstream-check", 2, 40.0), ("recheck", 1, 0.0)]
    );
}
