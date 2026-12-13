use super::*;
use crate::hub::{open_in_memory, tips};
use ignite_core::config::Candidate;
use ignite_core::ids::{CheckName, InputHash};
use ignite_core::protocol::hub::{ResultKey, TipCheckFailures};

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
            auto_freeze: false,
        },
    )
    .unwrap();
}

fn poll(conn: &mut Connection, platform: Os, history: &[&str], seconds: f64) -> Option<Commit> {
    apply(
        conn,
        &Command::Poll {
            master: sha("aaaa"),
            staging: sha(history.last().unwrap()),
            platform,
            history: history.iter().map(|name| sha(name)).collect(),
            green: None,
            revert: false,
        },
        Timestamp::EPOCH.plus_seconds(seconds),
    )
    .unwrap()
    .selected
}

fn finish(conn: &mut Connection, platform: Os, broken_build: bool) {
    apply(
        conn,
        &Command::Finished {
            commit: sha("bbbb"),
            platform,
            broken_build,
        },
        Timestamp::EPOCH,
    )
    .unwrap();
}

#[test]
fn the_first_receipt_and_the_newest_waiting_commit_survive_a_hub_restart() {
    let path = ignite_core::test_files::temp_dir()
        .join(format!("ignite-candidate-{}.sqlite", std::process::id()));
    let _ = std::fs::remove_file(&path);
    {
        let mut conn = crate::hub::open(&path).unwrap();
        setup(&conn);
        accept(&conn, &sha("bbbb"), Timestamp::EPOCH, false).unwrap();
        accept(
            &conn,
            &sha("bbbb"),
            Timestamp::EPOCH.plus_seconds(44.0),
            false,
        )
        .unwrap();
        accept(&conn, &sha("eeee"), Timestamp::EPOCH, false).unwrap();
        assert_eq!(poll(&mut conn, Os::Linux, &["bbbb"], 59.0), None);
        let state = status(&conn).unwrap().unwrap();
        assert_eq!(state.oldest_pending, Some(Timestamp::EPOCH));
        assert_eq!(state.waiting, 1);
    }
    let mut conn = crate::hub::open(&path).unwrap();
    assert_eq!(
        poll(&mut conn, Os::Linux, &["bbbb"], 60.0),
        Some(sha("bbbb"))
    );
    accept(
        &conn,
        &sha("cccc"),
        Timestamp::EPOCH.plus_seconds(62.0),
        false,
    )
    .unwrap();
    accept(
        &conn,
        &sha("dddd"),
        Timestamp::EPOCH.plus_seconds(63.0),
        true,
    )
    .unwrap();
    let history = ["bbbb", "cccc", "dddd"];
    let failure = TipCheckFailures {
        commit: sha("bbbb"),
        checks: vec![ResultKey {
            check: CheckName::new("unit:fails").unwrap(),
            platform: None,
            hash: InputHash::new("a".repeat(64)).unwrap(),
        }],
    };
    tips::note_check_failures(&mut conn, &failure).unwrap();
    tips::allow_newer_candidate(&conn, "dddd").unwrap();
    assert!(!tips::candidate(&conn).unwrap().unwrap().retry_on_new_tip);
    finish(&mut conn, Os::Linux, false);
    assert_eq!(poll(&mut conn, Os::Linux, &history, 64.0), None);
    assert_eq!(
        poll(&mut conn, Os::Macos, &history, 64.0),
        Some(sha("bbbb"))
    );
    drop(conn);
    let mut conn = crate::hub::open(&path).unwrap();
    let state = status(&conn).unwrap().unwrap();
    assert_eq!(state.latest_pending, Some(sha("dddd")));
    assert_eq!(
        state.oldest_pending,
        Some(Timestamp::EPOCH.plus_seconds(62.0))
    );
    assert_eq!(state.urgent, Some(EarlyCut::Repair));
    finish(&mut conn, Os::Macos, false);
    assert_eq!(
        poll(&mut conn, Os::Linux, &history, 65.0),
        Some(sha("dddd"))
    );
    assert_eq!(poll(&mut conn, Os::Macos, &["bbbb"], 66.0), None);
    assert_eq!(status(&conn).unwrap().unwrap().pinned, Some(sha("dddd")));
    drop(conn);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn a_retry_and_the_peer_share_build_and_check_reservations() {
    let mut conn = open_in_memory().unwrap();
    setup(&conn);
    accept(&conn, &sha("bbbb"), Timestamp::EPOCH, true).unwrap();
    assert_eq!(
        poll(&mut conn, Os::Linux, &["bbbb"], 1.0),
        Some(sha("bbbb"))
    );
    let mut reserve = |platform, name: &str, cpu_s| {
        apply(
            &mut conn,
            &Command::Reserve {
                commit: sha("bbbb"),
                platform,
                checks: vec![(CheckName::new(name).unwrap(), cpu_s)],
            },
            Timestamp::EPOCH,
        )
        .unwrap()
        .admitted
            == 1
    };
    assert!(reserve(Os::Linux, "build:all", 10.0));
    assert!(reserve(Os::Linux, "unit:main", 25.0));
    assert!(reserve(Os::Linux, "unit:main", 25.0));
    assert!(reserve(Os::Macos, "build:all", 5.0));
    assert!(!reserve(Os::Macos, "unit:main", 21.0));
    assert!(reserve(Os::Macos, "unit:main", 20.0));
    assert!(reserve(Os::Linux, "unit:main", 1.0));
    assert!(!reserve(Os::Linux, "unit:other", 1.0));
    assert!((status(&conn).unwrap().unwrap().reserved_cpu_s - 60.0).abs() < f64::EPSILON);
    finish(&mut conn, Os::Linux, false);
    finish(&mut conn, Os::Macos, false);
    assert_eq!(poll(&mut conn, Os::Linux, &["bbbb"], 100.0), None);
    apply(
        &mut conn,
        &Command::Urgent {
            commit: sha("bbbb"),
            reason: EarlyCut::Operator,
        },
        Timestamp::EPOCH,
    )
    .unwrap();
    assert_eq!(
        poll(&mut conn, Os::Linux, &["bbbb"], 101.0),
        Some(sha("bbbb"))
    );
    assert!(status(&conn).unwrap().unwrap().blocked.is_none());
    finish(&mut conn, Os::Linux, false);
    finish(&mut conn, Os::Macos, false);
    assert_eq!(poll(&mut conn, Os::Linux, &["bbbb"], 102.0), None);
}

#[test]
fn each_urgent_event_cuts_only_after_both_searches_finish() {
    for reason in [
        EarlyCut::Repair,
        EarlyCut::Revert,
        EarlyCut::Operator,
        EarlyCut::GreenRestored,
    ] {
        let mut conn = open_in_memory().unwrap();
        setup(&conn);
        accept(&conn, &sha("bbbb"), Timestamp::EPOCH, true).unwrap();
        assert_eq!(
            poll(&mut conn, Os::Linux, &["bbbb"], 1.0),
            Some(sha("bbbb"))
        );
        let history = ["bbbb", "cccc"];
        if reason != EarlyCut::GreenRestored {
            apply(
                &mut conn,
                &Command::Urgent {
                    commit: sha("cccc"),
                    reason,
                },
                Timestamp::EPOCH,
            )
            .unwrap();
        }
        finish(&mut conn, Os::Linux, true);
        assert_eq!(poll(&mut conn, Os::Macos, &history, 2.0), Some(sha("bbbb")));
        finish(&mut conn, Os::Macos, false);
        let selected = apply(
            &mut conn,
            &Command::Poll {
                master: sha("aaaa"),
                staging: sha("cccc"),
                history: history.iter().map(|c| sha(c)).collect(),
                platform: Os::Linux,
                green: (reason == EarlyCut::GreenRestored).then(|| sha("cccc")),
                revert: false,
            },
            Timestamp::EPOCH.plus_seconds(3.0),
        )
        .unwrap()
        .selected;
        assert_eq!(selected, Some(sha("cccc")));
    }
}

#[test]
fn an_out_of_date_poll_cannot_rewind_staging_or_reopen_promoted_work() {
    let mut conn = open_in_memory().unwrap();
    setup(&conn);
    for name in ["aaab", "bbbb", "cccc"] {
        accept(&conn, &sha(name), Timestamp::EPOCH, false).unwrap();
    }
    assert_eq!(
        poll(&mut conn, Os::Linux, &["aaab", "bbbb"], 1.0),
        Some(sha("bbbb"))
    );
    assert_eq!(
        poll(&mut conn, Os::Macos, &["aaab", "bbbb", "cccc"], 2.0),
        Some(sha("bbbb"))
    );
    finish(&mut conn, Os::Linux, false);
    finish(&mut conn, Os::Macos, false);
    assert_eq!(poll(&mut conn, Os::Linux, &["aaab"], 99.0), None);
    assert_eq!(
        status(&conn).unwrap().unwrap().latest_pending,
        Some(sha("cccc"))
    );
    assert_eq!(
        poll(&mut conn, Os::Macos, &["aaab", "bbbb", "cccc"], 99.0),
        Some(sha("cccc"))
    );
    conn.execute(
        "UPDATE tips SET state='verified' WHERE commit_sha='cccc'",
        [],
    )
    .unwrap();
    assert_eq!(
        poll(&mut conn, Os::Linux, &["aaab", "bbbb", "cccc"], 100.0),
        None
    );
    assert!(status(&conn).unwrap().unwrap().pinned.is_none());
    let current = Command::Poll {
        master: sha("cccc"),
        staging: sha("cccc"),
        history: vec![],
        platform: Os::Macos,
        green: None,
        revert: false,
    };
    assert!(
        apply(&mut conn, &current, Timestamp::EPOCH)
            .unwrap()
            .selected
            .is_none()
    );
    assert_eq!(poll(&mut conn, Os::Linux, &["aaab", "bbbb"], 101.0), None);
    assert!(status(&conn).unwrap().unwrap().pinned.is_none());
}
