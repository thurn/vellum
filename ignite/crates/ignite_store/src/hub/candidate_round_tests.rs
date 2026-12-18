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
            ..Policy::default()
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
            built: None,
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
            staging: None,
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
        EarlyCut::BuildRestored,
    ] {
        let mut conn = open_in_memory().unwrap();
        setup(&conn);
        accept(&conn, &sha("bbbb"), Timestamp::EPOCH, true).unwrap();
        assert_eq!(
            poll(&mut conn, Os::Linux, &["bbbb"], 1.0),
            Some(sha("bbbb"))
        );
        let history = ["bbbb", "cccc"];
        if reason != EarlyCut::BuildRestored {
            apply(
                &mut conn,
                &Command::Urgent {
                    staging: None,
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
                built: (reason == EarlyCut::BuildRestored).then(|| sha("cccc")),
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
        built: None,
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

fn seed_recent_repairs(conn: &Connection) {
    conn.execute_batch(
        "INSERT INTO tickets(id,title,created_at,created_by,updated_at,version)
          VALUES ('tk.2','Repair','now','agent','now',1), ('tk.0','Other repair','now','agent','now',1);
        INSERT INTO gate_fix_outcomes(close_seq,check_name,ticket,at,source,outcome) VALUES
         (1,'unit:a','tk.0','1970-01-01T00:00:00.000Z','gate','test-only'),
         (4,'unit:b','tk.0','1970-01-01T00:00:00.000Z','gate','product');
        INSERT INTO check_fix_outcomes(close_seq,check_name,ticket,at,source,outcome) VALUES
         (2,'unit:a','tk.0','1969-11-30T00:00:00.000Z','regression','product'),
         (3,'unit:b','tk.0','1970-01-01T00:00:00.000Z','regression','harness'),
         (5,'unit:c','tk.0','1970-01-01T00:00:00.000Z','regression','none'),
         (6,'unit:d','tk.0','1969-11-30T00:00:00.000Z','regression','test-only');
        INSERT INTO flaky(check_name,hash,commit_sha,machine,at) VALUES
         ('unit:flake','h','bbbb','m','1970-01-01T00:00:00.000Z'),
         ('unit:protected','h','bbbb','m','1970-01-01T00:00:00.000Z'),
         ('build:all','h','bbbb','m','1970-01-01T00:00:00.000Z');",
    )
    .unwrap();
}

#[test]
fn legacy_policy_cannot_switch_checks_and_candidate_recovery_uses_recent_ticketed_history() {
    use crate::hub::check_state;
    use ignite_core::protocol::hub::CheckState;
    use ignite_core::tipround::shared::Disposition;
    let mut conn = open_in_memory().unwrap();
    setup(&conn);
    accept(&conn, &sha("bbbb"), Timestamp::EPOCH, false).unwrap();
    assert_eq!(
        poll(&mut conn, Os::Linux, &["bbbb"], 61.0),
        Some(sha("bbbb"))
    );
    let mut active = policy(&conn).unwrap().unwrap();
    active.candidate.revert_first = true;
    let legacy: Policy = serde_json::from_str(&serde_json::to_string(&active).unwrap()).unwrap();
    assert!(legacy.protected.is_none());
    let reply: Reply = serde_json::from_str(r#"{"admitted":1}"#).unwrap();
    assert_eq!(reply.disposition, None);
    publish(&conn, &legacy).unwrap();
    let action = |check: &str| Command::Defer {
        commit: sha("bbbb"),
        platform: Os::Linux,
        check: CheckName::new(check).unwrap(),
    };
    assert!(apply(&mut conn, &action("unit:a"), Timestamp::EPOCH).is_err());
    active.protected = Some(["unit:protected".to_string(), "build".to_string()].into());
    publish(&conn, &active).unwrap();
    seed_recent_repairs(&conn);
    let decide = |conn: &mut Connection, name: &str| {
        apply(conn, &action(name), Timestamp::EPOCH)
            .unwrap()
            .disposition
            .unwrap()
    };
    assert_eq!(decide(&mut conn, "unit:a"), Disposition::NeedsTicket);
    for (check, off) in [
        ("unit:a", true),
        ("unit:b", false),
        ("unit:c", true),
        ("unit:d", false),
        ("unit:new", false),
        ("unit:flake", true),
        ("unit:protected", false),
        ("build:all", false),
    ] {
        conn.execute(
            "INSERT INTO checks(name,family,kind,state,check_group)
             VALUES (?1,'unit','regression','on','g')",
            [check],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO regressions(check_name,ticket,first_bad,last_good,state)
              VALUES(?1,'tk.2','bbbb','aaaa','open')",
            [check],
        )
        .unwrap();
        for _ in 0..2 {
            assert_eq!(
                decide(&mut conn, check),
                if off {
                    Disposition::Off
                } else {
                    Disposition::Keep
                }
            );
            assert_eq!(
                check_state::state(&conn, check).unwrap(),
                Some(if off { CheckState::Off } else { CheckState::On })
            );
        }
    }
    let changes: i64 = conn
        .query_row("SELECT count(*) FROM check_state_changes", [], |r| r.get(0))
        .unwrap();
    assert_eq!(changes, 3);
    conn.execute(
        "UPDATE check_state_changes SET actor='operator' WHERE check_name='unit:a'",
        [],
    )
    .unwrap();
    conn.execute(
        "UPDATE regressions SET ticket='tk.0' WHERE check_name='unit:c'",
        [],
    )
    .unwrap();
    for name in ["unit:a", "unit:c"] {
        assert_eq!(decide(&mut conn, name), Disposition::Keep);
        assert_eq!(
            check_state::state(&conn, name).unwrap(),
            Some(CheckState::Off)
        );
    }
    finish(&mut conn, Os::Linux, false);
    assert!(apply(&mut conn, &action("unit:a"), Timestamp::EPOCH).is_err());
    active.candidate.enabled = false;
    publish(&conn, &active).unwrap();
    assert!(apply(&mut conn, &action("unit:a"), Timestamp::EPOCH).is_err());
}

#[test]
fn old_pin_requests_still_work_and_legacy_replies_cannot_confirm_recovery() {
    #[derive(serde::Deserialize)]
    struct OldReply {
        admitted: usize,
    }

    let mut conn = open_in_memory().unwrap();
    setup(&conn);
    accept(&conn, &sha("bbbb"), Timestamp::EPOCH, false).unwrap();
    assert_eq!(
        poll(&mut conn, Os::Linux, &["bbbb"], 61.0),
        Some(sha("bbbb"))
    );
    let request =
        serde_json::from_str(r#"{"reserve":{"commit":"bbbb","platform":"linux","checks":[]}}"#)
            .unwrap();
    let old = apply(&mut conn, &request, Timestamp::EPOCH).unwrap();
    let wire = serde_json::to_value(old).unwrap();
    assert!(wire.get("revert_first").is_none() && wire.get("disposition").is_none());
    assert_eq!(
        serde_json::from_value::<Reply>(wire).unwrap().revert_first,
        None
    );

    let mut active = policy(&conn).unwrap().unwrap();
    active.candidate.revert_first = true;
    active.protected = Some(std::collections::BTreeSet::new());
    publish(&conn, &active).unwrap();
    let new = apply(&mut conn, &request, Timestamp::EPOCH).unwrap();
    assert_eq!(new.revert_first, Some(true));
    let legacy: OldReply = serde_json::from_value(serde_json::to_value(new).unwrap()).unwrap();
    assert_eq!(legacy.admitted, 0);
}

#[test]
fn a_new_attempt_on_the_same_pin_rejects_late_evidence_and_retries_after_a_block() {
    let mut conn = open_in_memory().unwrap();
    setup(&conn);
    let now = Timestamp::EPOCH;
    let commit = sha("bbbb");
    accept(&conn, &commit, now, true).unwrap();
    assert_eq!(
        poll(&mut conn, Os::Linux, &["bbbb"], 0.0),
        Some(commit.clone())
    );
    let start = Command::Begin {
        commit: commit.clone(),
        platform: Os::Linux,
    };
    let first = apply(&mut conn, &start, now).unwrap().serial.unwrap();
    let second = apply(&mut conn, &start, now).unwrap().serial.unwrap();
    let finish_command = |serial| Command::Attempt {
        serial,
        request: Box::new(Command::Finished {
            commit: commit.clone(),
            platform: Os::Linux,
            broken_build: false,
        }),
    };
    assert!(apply(&mut conn, &finish_command(first), now).is_err());
    apply(&mut conn, &finish_command(second), now).unwrap();
    finish(&mut conn, Os::Macos, false);
    assert!(status(&conn).unwrap().unwrap().pinned.is_none());
    apply(
        &mut conn,
        &Command::Urgent {
            staging: None,
            commit: commit.clone(),
            reason: EarlyCut::Operator,
        },
        now,
    )
    .unwrap();
    assert_eq!(
        poll(&mut conn, Os::Linux, &["bbbb"], 0.0),
        Some(commit.clone())
    );
    assert!(apply(&mut conn, &finish_command(second), now).is_err());
    let late = Command::Attempt {
        serial: second,
        request: Box::new(Command::Evidence {
            commit,
            platform: Os::Linux,
            passed: vec![],
        }),
    };
    assert!(apply(&mut conn, &late, now).is_err());
    assert!(status(&conn).unwrap().unwrap().completed.is_empty());
}

#[test]
fn a_master_jump_requires_git_ancestry_and_closes_the_old_incident_without_ledger_rows() {
    for pending in [false, true] {
        let mut conn = open_in_memory().unwrap();
        setup(&conn);
        let mut p = policy(&conn).unwrap().unwrap();
        p.candidate.revert_first = true;
        publish(&conn, &p).unwrap();
        let now = Timestamp::EPOCH;
        let platform = Os::Linux;
        accept(&conn, &sha("bbbb"), now, true).unwrap();
        assert_eq!(poll(&mut conn, platform, &["bbbb"], 0.0), Some(sha("bbbb")));
        if pending {
            poll(&mut conn, platform, &["bbbb", "cccc"], 0.0);
        }
        let master = sha("dddd");
        let updated = Command::Poll {
            master: master.clone(),
            staging: master.clone(),
            history: Vec::new(),
            platform,
            built: None,
            revert: false,
        };
        let proof = apply(&mut conn, &updated, now).unwrap().watermark.unwrap();
        assert_eq!(proof, sha(if pending { "cccc" } else { "bbbb" }));
        assert!(incidents::current(&conn).unwrap().is_some());
        apply(
            &mut conn,
            &Command::Advanced {
                master,
                platform,
                watermark: proof,
            },
            now,
        )
        .unwrap();
        assert!(apply(&mut conn, &updated, now).unwrap().selected.is_none());
        assert!(incidents::current(&conn).unwrap().is_none());
        assert!(poll(&mut conn, platform, &["bbbb"], 61.0).is_none());
        assert!(status(&conn).unwrap().unwrap().pinned.is_none());
    }
}

#[test]
fn urgent_requests_cannot_reopen_a_stale_commit_or_interrupt_a_running_pin() {
    let mut conn = open_in_memory().unwrap();
    let now = Timestamp::EPOCH;
    let cut = |commit: &str, staging: &str| Command::Urgent {
        commit: sha(commit),
        staging: Some(sha(staging)),
        reason: EarlyCut::Operator,
    };
    assert!(apply(&mut conn, &cut("bbbb", "bbbb"), now).is_err());
    setup(&conn);
    assert!(apply(&mut conn, &cut("aaaa", "bbbb"), now).is_err());
    apply(&mut conn, &cut("bbbb", "bbbb"), now).unwrap();
    let pin = poll(&mut conn, Os::Linux, &["bbbb"], 0.0);
    assert_eq!(pin, Some(sha("bbbb")));
    apply(&mut conn, &cut("cccc", "cccc"), now).unwrap();
    assert_eq!(poll(&mut conn, Os::Macos, &["bbbb", "cccc"], 1.0), pin);
    finish(&mut conn, Os::Linux, false);
    finish(&mut conn, Os::Macos, false);
    assert_eq!(
        poll(&mut conn, Os::Linux, &["bbbb", "cccc", "dddd"], 2.0),
        Some(sha("dddd"))
    );
}

#[test]
fn only_the_current_canonical_build_attempt_can_restore_an_automatic_switch() {
    use crate::hub::{check_state, fleet};
    use ignite_core::protocol::hub::MachineRegister;
    let mut conn = open_in_memory().unwrap();
    setup(&conn);
    let mut policy = policy(&conn).unwrap().unwrap();
    policy.builds.insert("compile".into());
    publish(&conn, &policy).unwrap();
    let now = Timestamp::EPOCH.plus_seconds(1.0);
    let host = MachineId::new("m-1").unwrap();
    let peer = MachineId::new("m-2").unwrap();
    let platform = Os::Linux;
    for (machine, name) in [(&host, "a"), (&peer, "other")] {
        fleet::register(
            &conn,
            &MachineRegister {
                machine: machine.clone(),
                name: name.into(),
                os: platform,
                cores: 4,
                memory_mb: 4096,
                families: Vec::new(),
                version: String::new(),
            },
            now,
        )
        .unwrap();
    }
    let commit = sha("bbbb");
    accept(&conn, &commit, now, true).unwrap();
    assert_eq!(
        poll(&mut conn, platform, &["bbbb"], 1.0),
        Some(commit.clone())
    );
    let key = ResultKey {
        check: CheckName::new("compile:x").unwrap(),
        hash: InputHash::new("a".repeat(64)).unwrap(),
        platform: Some(platform),
    };
    conn.execute_batch(r#"INSERT INTO checks(name,family,kind,state,check_group) VALUES('compile:x','compile','regression','off','g');
      INSERT INTO tickets(id,title,status,created_at,created_by,updated_at,version,landed_at,landed)
      VALUES ('tk.1','Repair','closed','0','agent','0',1,'0','{"commits":["bbbb"]}');
      INSERT INTO regressions(check_name,ticket,first_bad,last_good,state)
      VALUES('compile:x','tk.1','aaab','aaaa','fixed');
      INSERT INTO check_state_changes(check_name,state,previous,actor,machine,note,ticket,at)
      VALUES('compile:x','off','on','ignite-upkeep','hub','upkeep switched it off instead of waiting for its repair.','tk.1','0');"#).unwrap();
    let read = Command::OffBuilds {
        checks: vec![key.check.clone()],
    };
    let repair = apply_by(&mut conn, &host, &read, now)
        .unwrap()
        .builds
        .remove(&key.check)
        .unwrap();
    let start = Command::Begin {
        platform,
        commit: commit.clone(),
    };
    let serial = apply_by(&mut conn, &host, &start, now)
        .unwrap()
        .serial
        .unwrap();
    conn.execute("INSERT INTO results(check_name,hash,platform,machine,outcome,record,at,last_lookup) VALUES('compile:x',?1,'linux','m-1','pass',1,?2,?2)",params![key.hash.as_str(),Timestamp::EPOCH.to_string()]).unwrap();
    let pass = Command::Attempt {
        serial,
        request: Box::new(Command::BuildPassed {
            platform,
            key,
            repair,
            commit,
        }),
    };
    assert!(apply_by(&mut conn, &host, &pass, now).is_err());
    conn.execute("UPDATE results SET at=?1", [now.to_string()])
        .unwrap();
    assert!(apply_by(&mut conn, &peer, &pass, now).is_err());
    policy.candidate.enabled = false;
    publish(&conn, &policy).unwrap();
    assert!(apply_by(&mut conn, &host, &pass, now).is_err());
    assert_eq!(
        check_state::state(&conn, "compile:x").unwrap(),
        Some(ignite_core::protocol::hub::CheckState::Off)
    );
}

#[test]
fn cold_builds_and_culprit_probes_spend_the_same_fleet_allowance() {
    let mut conn = open_in_memory().unwrap();
    setup(&conn);
    let now = Timestamp::EPOCH;
    accept(&conn, &sha("bbbb"), now, true).unwrap();
    poll(&mut conn, Os::Linux, &["bbbb"], 0.0);
    let probe = Command::Probe {
        platform: Os::Macos,
        checks: vec![CheckName::new("test:one").unwrap()],
    };
    conn.execute_batch("INSERT INTO records(machine,verb,class,queued_s,wall_s,cpu_s,peak_mb,ignite,at)
      VALUES('a','build','tip',0,10,59,0,'aaaa','now'), ('a','land','land',0,10,100,0,'aaaa','now')").unwrap();
    assert_eq!(apply(&mut conn, &probe, now).unwrap().admitted, 1);
    assert!(apply(&mut conn, &probe, now).unwrap().shortfall.is_some());
    assert!((status(&conn).unwrap().unwrap().reserved_cpu_s - 60.0).abs() < f64::EPSILON);
}

#[test]
fn a_merged_pin_keeps_every_receipts_witnesses_and_rejects_stale_attempts() {
    let mut conn = open_in_memory().unwrap();
    setup(&conn);
    let now = Timestamp::EPOCH;
    let first = sha("bbbb");
    let last = sha("cccc");
    let one = CheckName::new("client:one").unwrap();
    let two = CheckName::new("client:two").unwrap();
    let three = CheckName::new("client:three").unwrap();
    for (commit, check) in [(&first, &one), (&last, &two)] {
        accept(&conn, commit, now, false).unwrap();
        accept_catches(&conn, commit, std::slice::from_ref(check), now).unwrap();
    }
    assert_eq!(
        poll(&mut conn, Os::Linux, &["bbbb", "cccc"], 0.0),
        Some(last.clone())
    );
    let start = Command::Begin {
        commit: last.clone(),
        platform: Os::Linux,
    };
    let initial = apply(&mut conn, &start, now).unwrap();
    assert_eq!(
        initial.displaced_catches,
        Some([one.clone(), two.clone()].into())
    );
    accept(&conn, &first, now, false).unwrap();
    accept_catches(&conn, &first, std::slice::from_ref(&three), now).unwrap();
    let finish = Command::Attempt {
        serial: initial.serial.unwrap(),
        request: Box::new(Command::Finished {
            commit: last.clone(),
            platform: Os::Linux,
            broken_build: false,
        }),
    };
    assert!(apply(&mut conn, &finish, now).is_err());
    let retry = apply(&mut conn, &start, now).unwrap();
    assert_eq!(
        retry.displaced_catches,
        Some([one, two, three.clone()].into())
    );
    accept_catches(&conn, &first, &[three], now).unwrap();
    let finish = Command::Attempt {
        serial: retry.serial.unwrap(),
        request: Box::new(Command::Finished {
            commit: last,
            platform: Os::Linux,
            broken_build: false,
        }),
    };
    apply(&mut conn, &finish, now).unwrap();
    let previous: Reply = serde_json::from_str(r#"{"admitted":1}"#).unwrap();
    assert!(previous.displaced_catches.is_none());
}

#[path = "recovery_size_tests.rs"]
mod recovery_size;
#[path = "waiver_tests.rs"]
mod waiver_tests;

#[path = "nightly_rotation_tests.rs"]
mod rotation_tests;

#[test]
fn a_failed_pin_settles_a_platform_whose_attempts_reserve_nothing() {
    let mut conn = open_in_memory().unwrap();
    setup(&conn);
    let now = Timestamp::EPOCH;
    accept(&conn, &sha("bbbb"), now, true).unwrap();
    assert_eq!(
        poll(&mut conn, Os::Linux, &["bbbb"], 0.0),
        Some(sha("bbbb"))
    );
    finish(&mut conn, Os::Macos, false);
    // Linux ends each round in an error before it reports, then begins again.
    let begin = Command::Begin {
        commit: sha("bbbb"),
        platform: Os::Linux,
    };
    for _ in 0..retry::IDLE_ATTEMPTS {
        apply(&mut conn, &begin, now).unwrap();
        assert_eq!(status(&conn).unwrap().unwrap().pinned, Some(sha("bbbb")));
    }
    apply(&mut conn, &begin, now).unwrap();
    let settled = status(&conn).unwrap().unwrap();
    assert_eq!(settled.pinned, None);
    assert!(settled.completed.contains(&Os::Linux));
    // The urgent cut that waited behind the failed pin goes ahead.
    let history = ["bbbb", "cccc"];
    accept(&conn, &sha("cccc"), now, true).unwrap();
    assert_eq!(poll(&mut conn, Os::Linux, &history, 1.0), Some(sha("cccc")));
}

#[test]
fn a_train_request_cannot_start_a_legacy_round() {
    let mut conn = open_in_memory().unwrap();
    setup(&conn);
    let now = Timestamp::EPOCH;
    accept(&conn, &sha("bbbb"), now, true).unwrap();
    let command = serde_json::from_value(serde_json::json!({
        "train":{"version":1,"action":{"poll":{
            "platform":"linux", "master":"aaaa", "staging":"bbbb", "history":["bbbb"]
        }}}
    }))
    .unwrap();
    let result = apply(&mut conn, &command, now);
    assert!(matches!(result, Err(StoreError::Rejected(_))));
    assert_eq!(status(&conn).unwrap().unwrap().pinned, None);
    let selected = poll(&mut conn, Os::Linux, &["bbbb"], 0.0);
    assert_eq!(selected, Some(sha("bbbb")));
}
