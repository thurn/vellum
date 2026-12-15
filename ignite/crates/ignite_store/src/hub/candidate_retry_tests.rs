use super::super::*;
use crate::hub::open_in_memory;
use ignite_core::config::Candidate;
use ignite_core::tipround::shared::{FAILED_CHECK, NO_RESULT, Obstacle};

fn sha(value: &str) -> Commit {
    Commit::new(value).unwrap()
}

fn setup(conn: &Connection) {
    publish(
        conn,
        &Policy {
            candidate: Candidate {
                enabled: true,
                landings: 2,
                max_wait_minutes: 1,
                budget_cpu_minutes: 1,
                canonical_hosts: [(Os::Linux, "a".into()), (Os::Macos, "b".into())].into(),
                ..Candidate::default()
            },
            ..Policy::default()
        },
    )
    .unwrap();
}

/// Polls with `cccc` landed after the pin long enough ago that the wait alone would cut it.
fn poll(conn: &mut Connection, seconds: f64) -> Option<Commit> {
    apply(
        conn,
        &Command::Poll {
            master: sha("aaaa"),
            staging: sha("cccc"),
            platform: Os::Linux,
            history: vec![sha("bbbb"), sha("cccc")],
            green: None,
            revert: false,
        },
        Timestamp::EPOCH.plus_seconds(seconds),
    )
    .unwrap()
    .selected
}

fn obstacle(cause: &str) -> Obstacle {
    Obstacle {
        check: CheckName::new("unit:main").unwrap(),
        cause: cause.to_owned(),
        inputs: Vec::new(),
        broken_green: false,
        infrastructure: false,
        repair: None,
    }
}

/// Runs one round of the pin `bbbb` that spends the whole allowance and leaves `missing`
/// checks without a verdict on each platform, plus a failure on Linux when `fails`.
fn exhaust(conn: &mut Connection, missing: u32, fails: bool) {
    let reply = apply(
        conn,
        &Command::Reserve {
            commit: sha("bbbb"),
            platform: Os::Macos,
            checks: vec![(CheckName::new("unit:main").unwrap(), 61.0)],
        },
        Timestamp::EPOCH,
    )
    .unwrap();
    assert!(reply.shortfall.is_some());
    for platform in [Os::Linux, Os::Macos] {
        let mut obstacles = vec![obstacle(&format!("{NO_RESULT}past the CPU budget"))];
        if fails && platform == Os::Linux {
            obstacles.push(obstacle(FAILED_CHECK));
        }
        apply(
            conn,
            &Command::Blocked {
                commit: sha("bbbb"),
                platform,
                broken_build: false,
                obstacles,
                omitted: missing - 1,
            },
            Timestamp::EPOCH,
        )
        .unwrap();
    }
    assert!(status(conn).unwrap().unwrap().pinned.is_none());
}

fn pinned_at_bbbb(conn: &mut Connection) {
    setup(conn);
    accept(conn, &sha("bbbb"), Timestamp::EPOCH, false).unwrap();
    accept(
        conn,
        &sha("cccc"),
        Timestamp::EPOCH.plus_seconds(60.0),
        false,
    )
    .unwrap();
    assert_eq!(
        apply(
            conn,
            &Command::Poll {
                master: sha("aaaa"),
                staging: sha("bbbb"),
                platform: Os::Linux,
                history: vec![sha("bbbb")],
                green: None,
                revert: false,
            },
            Timestamp::EPOCH.plus_seconds(60.0),
        )
        .unwrap()
        .selected,
        Some(sha("bbbb"))
    );
}

#[test]
fn a_pin_that_ran_out_of_budget_is_verified_again_while_its_missing_results_fall() {
    let mut conn = open_in_memory().unwrap();
    pinned_at_bbbb(&mut conn);
    exhaust(&mut conn, 10, false);
    assert_eq!(poll(&mut conn, 120.0), Some(sha("bbbb")));
    let state = status(&conn).unwrap().unwrap();
    assert!(state.blocked.is_none());
    assert!(
        state.reserved_cpu_s.abs() < f64::EPSILON,
        "a fresh allowance"
    );
    exhaust(&mut conn, 4, false);
    assert_eq!(poll(&mut conn, 180.0), Some(sha("bbbb")));
    // A round that verified nothing more hands the candidate on to the newest commit.
    exhaust(&mut conn, 4, false);
    assert_eq!(poll(&mut conn, 240.0), Some(sha("cccc")));
}

#[test]
fn a_repair_waits_for_a_clean_budget_retry_but_not_for_a_stalled_one() {
    let mut conn = open_in_memory().unwrap();
    pinned_at_bbbb(&mut conn);
    accept(&conn, &sha("cccc"), Timestamp::EPOCH, true).unwrap();
    exhaust(&mut conn, 5396, false);
    assert_eq!(poll(&mut conn, 61.0), Some(sha("bbbb")));
    exhaust(&mut conn, 10, false);
    assert_eq!(poll(&mut conn, 62.0), Some(sha("bbbb")));
    // Even below both cut thresholds, the repair is still urgent once progress stops.
    exhaust(&mut conn, 10, false);
    assert_eq!(poll(&mut conn, 63.0), Some(sha("cccc")));
}

#[test]
fn an_observed_failure_lets_a_repair_displace_a_budget_retry() {
    let mut conn = open_in_memory().unwrap();
    pinned_at_bbbb(&mut conn);
    accept(&conn, &sha("cccc"), Timestamp::EPOCH, true).unwrap();
    let report = serde_json::from_value(serde_json::json!({
        "commit": "bbbb",
        "checks": [{"check": "unit:test", "hash": "ac".repeat(32), "platform": null}]
    }))
    .unwrap();
    crate::hub::tips::note_check_failures(&mut conn, &report).unwrap();
    exhaust(&mut conn, 10, false);
    assert_eq!(poll(&mut conn, 61.0), Some(sha("cccc")));
}

#[test]
fn a_later_repair_does_not_hide_an_operator_cut() {
    let mut conn = open_in_memory().unwrap();
    pinned_at_bbbb(&mut conn);
    apply(
        &mut conn,
        &Command::Urgent {
            staging: None,
            commit: sha("cccc"),
            reason: EarlyCut::Operator,
        },
        Timestamp::EPOCH,
    )
    .unwrap();
    accept(&conn, &sha("dddd"), Timestamp::EPOCH, true).unwrap();
    exhaust(&mut conn, 10, false);
    let next = apply(
        &mut conn,
        &Command::Poll {
            master: sha("aaaa"),
            staging: sha("dddd"),
            platform: Os::Linux,
            history: vec![sha("bbbb"), sha("cccc"), sha("dddd")],
            green: None,
            revert: false,
        },
        Timestamp::EPOCH.plus_seconds(61.0),
    )
    .unwrap();
    assert_eq!(next.selected, Some(sha("dddd")));
}

#[test]
fn a_pin_with_a_failed_check_is_handed_on_to_the_newest_commit() {
    let mut conn = open_in_memory().unwrap();
    pinned_at_bbbb(&mut conn);
    exhaust(&mut conn, 10, true);
    assert_eq!(poll(&mut conn, 120.0), Some(sha("cccc")));
}

#[test]
fn a_non_failing_blocked_peer_does_not_block_confirm() {
    let mut conn = open_in_memory().unwrap();
    pinned_at_bbbb(&mut conn);
    let macos = apply(
        &mut conn,
        &Command::Begin {
            commit: sha("bbbb"),
            platform: Os::Macos,
        },
        Timestamp::EPOCH,
    )
    .unwrap()
    .serial
    .unwrap();
    apply(
        &mut conn,
        &Command::Blocked {
            commit: sha("bbbb"),
            platform: Os::Linux,
            broken_build: false,
            obstacles: vec![obstacle(&format!("{NO_RESULT}no listing"))],
            omitted: 0,
        },
        Timestamp::EPOCH,
    )
    .unwrap();
    apply(
        &mut conn,
        &Command::Attempt {
            serial: macos,
            request: Box::new(Command::Confirm {
                commit: sha("bbbb"),
                platform: Os::Macos,
                uncached: Vec::new(),
                waived: Vec::new(),
                advisories: Vec::new(),
                nightly: Vec::new(),
            }),
        },
        Timestamp::EPOCH,
    )
    .unwrap();
}

#[test]
fn a_failing_blocked_peer_still_blocks_confirm() {
    let mut conn = open_in_memory().unwrap();
    pinned_at_bbbb(&mut conn);
    let macos = apply(
        &mut conn,
        &Command::Begin {
            commit: sha("bbbb"),
            platform: Os::Macos,
        },
        Timestamp::EPOCH,
    )
    .unwrap()
    .serial
    .unwrap();
    apply(
        &mut conn,
        &Command::Blocked {
            commit: sha("bbbb"),
            platform: Os::Linux,
            broken_build: false,
            obstacles: vec![obstacle(FAILED_CHECK)],
            omitted: 0,
        },
        Timestamp::EPOCH,
    )
    .unwrap();
    let err = apply(
        &mut conn,
        &Command::Attempt {
            serial: macos,
            request: Box::new(Command::Confirm {
                commit: sha("bbbb"),
                platform: Os::Macos,
                uncached: Vec::new(),
                waived: Vec::new(),
                advisories: Vec::new(),
                nightly: Vec::new(),
            }),
        },
        Timestamp::EPOCH,
    )
    .unwrap_err();
    assert!(
        err.to_string()
            .contains("candidate results changed before promotion"),
        "unexpected error: {err}"
    );
    // Rejecting confirmation settles the failed pin instead of leaving macOS
    // livelocked on the same commit forever.
    assert_eq!(status(&conn).unwrap().unwrap().pinned, None);
    assert_eq!(poll(&mut conn, 120.0), Some(sha("cccc")));
}

#[test]
fn an_offline_canonical_host_does_not_block_settling_a_failed_pin_or_retry_hosts() {
    let mut conn = open_in_memory().unwrap();
    setup(&conn);
    let epoch = Timestamp::EPOCH.to_string();
    let offline = Timestamp::EPOCH.plus_seconds(crate::hub::fleet_settings::ONLINE_SECONDS + 60.0);
    let recent = offline.to_string();
    conn.execute(
        "INSERT INTO machines (id, name, os, cores, memory_mb, version, last_seen) VALUES
           ('m-a', 'a', 'linux', 16, 32768, 'x', ?1),
           ('m-b', 'b', 'macos', 16, 32768, 'x', ?2)",
        params![epoch, recent],
    )
    .unwrap();
    accept(&conn, &sha("bbbb"), offline, false).unwrap();
    accept(&conn, &sha("cccc"), offline.plus_seconds(10.0), false).unwrap();
    let selected = apply(
        &mut conn,
        &Command::Poll {
            master: sha("aaaa"),
            staging: sha("bbbb"),
            platform: Os::Macos,
            history: vec![sha("bbbb")],
            green: None,
            revert: false,
        },
        offline.plus_seconds(60.0),
    )
    .unwrap()
    .selected;
    assert_eq!(selected, Some(sha("bbbb")));

    // While macOS is waiting on peers, retry_hosts skips the offline Linux host.
    apply(
        &mut conn,
        &Command::Waiting {
            commit: sha("bbbb"),
            platform: Os::Macos,
        },
        offline.plus_seconds(65.0),
    )
    .unwrap();
    assert_eq!(
        retry_hosts(&conn, offline.plus_seconds(65.0)).unwrap(),
        [(Os::Macos, "b".into())].into()
    );

    // When macOS blocks on a failing check, the pin settles without waiting for offline Linux.
    apply(
        &mut conn,
        &Command::Blocked {
            commit: sha("bbbb"),
            platform: Os::Macos,
            broken_build: false,
            obstacles: vec![obstacle(FAILED_CHECK)],
            omitted: 0,
        },
        offline.plus_seconds(70.0),
    )
    .unwrap();
    assert_eq!(status(&conn).unwrap().unwrap().pinned, None);

    // The next poll can cut the newer staging commit immediately.
    let next = apply(
        &mut conn,
        &Command::Poll {
            master: sha("aaaa"),
            staging: sha("cccc"),
            platform: Os::Macos,
            history: vec![sha("bbbb"), sha("cccc")],
            green: None,
            revert: false,
        },
        offline.plus_seconds(140.0),
    )
    .unwrap()
    .selected;
    assert_eq!(next, Some(sha("cccc")));
}
