use std::collections::BTreeMap;

use ignite_core::ids::CheckName;
use ignite_core::protocol::hub::{
    CHECK_PAGE_BYTES, CheckState, CheckStates, CheckStatsPage, CheckStatsReply,
};
use ignite_store::hub::checks;

use super::*;

#[test]
fn history_pages_keep_all_checks_requested_areas_and_family_totals() {
    let hub = TestHub::start("history-pages");
    list_check(&hub, "rust:d", "rust");
    list_check(&hub, "rust:a", "rust");
    {
        let mut conn = hub.conn.lock().unwrap();
        for check in ["rust:a", "rust:b", "rust:c", "rust-extra:a"] {
            checks::count_run(&mut conn, check, &["src".to_owned()], false, 0).unwrap();
            checks::count_run(&mut conn, check, &["tests".to_owned()], true, 0).unwrap();
        }
        checks::add_cost(&conn, "rust:e", 21.0, "cpu_s", 0).unwrap();
    }
    let path = "/checks/stats?family=rust&area=src";
    let (_, full) = hub.send("GET", path, None, false);
    let full: CheckStatsReply = serde_json::from_value(full).unwrap();
    assert_eq!(full.checks.len(), 5);
    assert_eq!(full.runs, Some(6));

    let mut checks = Vec::new();
    let mut after = String::new();
    for expected in [Some("rust:b"), Some("rust:d"), None] {
        let path = format!("{path}&limit=2{after}");
        let (status, value) = hub.send("GET", &path, None, false);
        assert_eq!(status, 200);
        assert!(value.to_string().len() <= CHECK_PAGE_BYTES);
        let page: CheckStatsPage = serde_json::from_value(value).unwrap();
        assert_eq!(page.reply.family, "rust");
        // Only the first page sums the family's runs, which reads every row the family has.
        let (runs, rate) = if after.is_empty() {
            (full.runs, 0.5_f64)
        } else {
            (None, 0.0)
        };
        assert_eq!(page.reply.runs, runs);
        assert_eq!(page.reply.family_rate.to_bits(), rate.to_bits());
        assert_eq!(page.reply.startup_cpu_s, full.startup_cpu_s);
        assert_eq!(page.next_after.as_ref().map(CheckName::as_str), expected);
        checks.extend(page.reply.checks);
        after = expected.map_or_else(String::new, |cursor| format!("&after={cursor}"));
    }
    assert_eq!(checks, full.checks);
    assert_eq!(checks[0].areas[0].area, "src");
    assert!(checks[3].areas.is_empty());
    assert_eq!(checks[4].median_cost, Some(21.0));

    assert_eq!(
        hub.send("GET", &format!("{path}&limit=0"), None, false).0,
        400
    );
}

/// Tip verification asks with `platform=` for each check's newest result on that platform, at
/// any input hash, read as it is now even when the rest of the record is the day's frozen one.
#[test]
fn a_platform_asks_for_each_checks_newest_result_on_it() {
    let hub = TestHub::start("last-results");
    list_check(&hub, "rust:a", "rust");
    list_check(&hub, "rust:b", "rust");
    {
        let conn = hub.conn.lock().unwrap();
        for (check, hash, platform, at) in [
            ("rust:a", "h1", "", "2026-12-10T09:00:00.000Z"),
            ("rust:a", "h2", "", "2026-12-10T15:30:00.000Z"),
            ("rust:a", "h3", "macos", "2026-12-10T20:00:00.000Z"),
            ("rust:b", "h1", "macos", "2026-12-10T10:00:00.000Z"),
        ] {
            conn.execute(
                "INSERT INTO results (check_name, hash, platform, outcome, machine, record, at,
                                      last_lookup)
                 VALUES (?1, ?2, ?3, 'pass', 'm-1', 1, ?4, ?4)",
                [check, hash, platform, at],
            )
            .unwrap();
        }
    }
    let newest = |query: &str| {
        let (status, value) = hub.send("GET", &format!("/checks/stats?{query}"), None, false);
        assert_eq!(status, 200);
        let reply: CheckStatsReply = serde_json::from_value(value).unwrap();
        reply
            .checks
            .iter()
            .map(|check| check.last_result.map(|at| at.to_string()))
            .collect::<Vec<_>>()
    };
    let portable = Some("2026-12-10T15:30:00.000Z".to_owned());
    assert_eq!(
        newest("family=rust&day=20432&platform="),
        [portable.clone(), None]
    );
    assert_eq!(
        newest("family=rust&day=20432&platform=&limit=1"),
        [portable]
    );
    assert_eq!(
        newest("family=rust&platform=macos"),
        [
            Some("2026-12-10T20:00:00.000Z".to_owned()),
            Some("2026-12-10T10:00:00.000Z".to_owned())
        ]
    );
    assert_eq!(newest("family=rust"), [None, None]);
}

#[test]
fn replay_rejects_unbounded_windows_and_preserves_an_empty_sample() {
    let hub = TestHub::start("replay-window");
    for path in [
        "/checks/replay",
        "/checks/replay?days=0",
        "/checks/replay?days=32",
    ] {
        assert_eq!(hub.send("GET", path, None, false).0, 400);
    }
    let (status, body) = hub.send("GET", "/checks/replay?days=14", None, false);
    assert_eq!(status, 200);
    assert_eq!(body, json!({"rows":[],"truncated":false}));
}

/// A gate asks this about a few checks of a family too large to read.
#[test]
fn named_checks_answer_with_only_their_states() {
    let hub = TestHub::start("named-states");
    for name in ["rust:a", "rust:b", "rust:c"] {
        list_check(&hub, name, "rust");
    }
    hub.conn
        .lock()
        .unwrap()
        .execute("UPDATE checks SET state = 'off' WHERE name = 'rust:b'", [])
        .unwrap();
    let path = "/checks/stats?family=rust&limit=1&check=rust:a&check=rust:b&check=rust:gone";
    let (code, value) = hub.send("GET", path, None, false);
    assert_eq!(code, 200);
    let reply: CheckStates = serde_json::from_value(value).unwrap();
    let states: BTreeMap<_, _> = reply
        .states
        .iter()
        .map(|(name, state)| (name.as_str(), *state))
        .collect();
    assert_eq!(
        states,
        [("rust:a", CheckState::On), ("rust:b", CheckState::Off)].into()
    );
    let unnamed = "/checks/stats?check=no-family";
    assert_eq!(hub.send("GET", unnamed, None, false).0, 400);
}

/// A sweep of deferred checks asks this about a family with hundreds of thousands of checks.
#[test]
fn a_family_answers_with_only_its_checks_that_are_not_on() {
    let hub = TestHub::start("not-on");
    for name in ["rust:a", "rust:b", "rust:c", "rust:d"] {
        list_check(&hub, name, "rust");
    }
    list_check(&hub, "script:a", "script");
    hub.conn
        .lock()
        .unwrap()
        .execute_batch(
            "UPDATE checks SET state = 'off' WHERE name IN ('rust:b', 'script:a');
             UPDATE checks SET state = 'uncached' WHERE name = 'rust:d';",
        )
        .unwrap();
    let read = |more: &str| {
        let path = format!("/checks/stats?family=rust&limit=10&area=&not_on=1{more}");
        let (code, value) = hub.send("GET", &path, None, false);
        assert_eq!(code, 200);
        let page: CheckStatsPage = serde_json::from_value(value).unwrap();
        assert_eq!(page.next_after, None);
        page.reply
            .checks
            .into_iter()
            .map(|row| (row.check.as_str().to_owned(), row.state))
            .collect::<Vec<_>>()
    };
    let off = ("rust:b".to_owned(), CheckState::Off);
    let uncached = ("rust:d".to_owned(), CheckState::Uncached);
    assert_eq!(read(""), [off, uncached.clone()]);
    assert_eq!(read("&after=rust:b"), [uncached]);
}

#[test]
fn a_gate_without_area_counts_batches_two_cost_pages_under_the_same_byte_limit() {
    use ignite_core::protocol::hub::{CHECK_COST_PAGE_SIZE, CHECK_STATS_PAGE_SIZE};

    let old_limit = 2 * CHECK_STATS_PAGE_SIZE;
    let total = old_limit + 1;
    let hub = TestHub::start("gate-cost-pages");
    hub.conn
        .lock()
        .unwrap()
        .execute(
            "WITH RECURSIVE n(i) AS (VALUES(1) UNION ALL SELECT i+1 FROM n WHERE i < ?1)
             INSERT INTO checks (name, family, kind, check_group)
             SELECT printf('unit:%05d', i), 'unit', 'regression', 'g' FROM n",
            [i64::try_from(total).unwrap()],
        )
        .unwrap();
    let read = |limit: usize, area: &str, after: &str| {
        let path = format!("/checks/stats?family=unit&limit={limit}&area={area}{after}");
        let (status, value) = hub.send("GET", &path, None, false);
        assert_eq!(status, 200);
        assert!(value.to_string().len() <= CHECK_PAGE_BYTES);
        serde_json::from_value::<CheckStatsPage>(value).unwrap()
    };
    let first = read(old_limit, "", "");
    assert_eq!(first.reply.checks.len(), old_limit);
    let after = format!("&after={}", first.next_after.unwrap());
    let last = read(old_limit, "", &after);
    assert_eq!(last.reply.checks.len(), 1);
    assert_eq!(last.next_after, None);

    let whole = read(CHECK_COST_PAGE_SIZE, "", "");
    assert_eq!(whole.reply.checks.len(), total);
    assert_eq!(whole.next_after, None);
    assert_eq!(whole.reply.checks[..old_limit], first.reply.checks);
    assert_eq!(whole.reply.checks[old_limit..], last.reply.checks);

    let by_area = read(CHECK_COST_PAGE_SIZE, "src", "");
    assert_eq!(by_area.reply.checks.len(), CHECK_STATS_PAGE_SIZE);
    assert!(by_area.next_after.is_some());
}

#[test]
fn stats_pages_compress_with_zstd_when_asked() {
    let hub = TestHub::start("stats-zstd");
    hub.conn
        .lock()
        .unwrap()
        .execute(
            "INSERT INTO checks (name, family, kind, check_group)
             VALUES ('unit:a', 'unit', 'regression', 'g'),
                    ('unit:b', 'unit', 'regression', 'g')",
            [],
        )
        .unwrap();
    let conn = hub.conn.lock().unwrap();
    let now = Timestamp::EPOCH;
    let plain_query = vec![
        ("family".to_owned(), "unit".to_owned()),
        ("limit".to_owned(), "10".to_owned()),
    ];
    let plain = crate::routes::check_page::stats(&conn, &plain_query, now).unwrap();
    assert_eq!(plain.status, 200);
    assert_eq!(plain.content_type, "application/json");

    let mut zstd_query = plain_query;
    zstd_query.push(("zstd".to_owned(), "1".to_owned()));
    let packed = crate::routes::check_page::stats(&conn, &zstd_query, now).unwrap();
    assert_eq!(packed.status, 200);
    assert_eq!(packed.content_type, "application/zstd");
    let decoded = zstd::decode_all(packed.body.as_slice()).unwrap();
    assert_eq!(decoded, plain.body);
}
