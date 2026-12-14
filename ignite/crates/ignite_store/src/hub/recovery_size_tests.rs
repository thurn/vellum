//! Missing results block promotion without hiding the recovery evidence.
use super::*;
use ignite_core::tipround::shared::{MISSING_RESULT, Obstacle};

fn absent(i: usize) -> Obstacle {
    Obstacle {
        check: format!("sample-interface:recording/seat/view/phone/landscape/variant/high-contrast/breakpoint/user/{i:06}")
            .parse()
            .unwrap(),
        cause: MISSING_RESULT.into(),
        inputs: vec![],
        broken_green: false,
        infrastructure: false,
        repair: None,
    }
}

#[test]
fn a_large_budget_shortfall_keeps_the_last_conflict_and_infrastructure_failure() {
    let mut conn = open_in_memory().unwrap();
    setup(&conn);
    let mut p = policy(&conn).unwrap().unwrap();
    p.candidate.revert_first = true;
    publish(&conn, &p).unwrap();
    let now = Timestamp::EPOCH;
    let platform = Os::Linux;
    let commit = sha("bbbb");
    accept(&conn, &commit, now, true).unwrap();
    assert_eq!(
        poll(&mut conn, platform, &["bbbb"], 0.0),
        Some(commit.clone())
    );

    let mut obstacles: Vec<_> = (0..236_933).map(absent).collect();
    let checks = std::iter::once(("unit:first".parse().unwrap(), 60.0))
        .chain(obstacles.iter().map(|o| (o.check.clone(), 1.0)))
        .collect();
    let reserve = apply(
        &mut conn,
        &Command::Reserve {
            commit: commit.clone(),
            platform,
            checks,
        },
        now,
    )
    .unwrap();
    assert_eq!(reserve.admitted, 1);
    assert!(reserve.shortfall.is_some());

    conn.execute_batch(
        "INSERT INTO tickets(id,title,created_at,created_by,updated_at,version)
           VALUES ('t.2','Repair','now','agent','now',1);
         INSERT INTO regressions(check_name,ticket,first_bad,last_good,state)
           VALUES('unit:last','t.2','bbbb','aaaa','open');",
    )
    .unwrap();
    let mut failure = absent(236_933);
    failure.check = "unit:last".parse().unwrap();
    failure.inputs = vec!["workspace/src".into()];
    failure.broken_green = true;
    failure.cause = "build failure".into();
    let mut infra = absent(236_934);
    infra.infrastructure = true;
    infra.cause = "machine build failure".into();
    obstacles.extend([infra.clone(), failure.clone(), failure.clone()]);
    let legacy = serde_json::to_string(&obstacles[..obstacles.len() - 1]).unwrap();
    assert!(legacy.len() > 45 * 1024 * 1024);
    apply(
        &mut conn,
        &Command::Blocked {
            commit: commit.clone(),
            platform,
            broken_build: true,
            obstacles,
            omitted: 0,
        },
        now,
    )
    .unwrap();
    finish(&mut conn, Os::Macos, false);
    let current = status(&conn).unwrap().unwrap();
    assert!(current.blocked.is_some());
    assert!(!incidents::promoted(&conn, &commit).unwrap());
    let issue = current.recovery.unwrap();
    assert_eq!(issue.missing_results, 236_933);
    assert_eq!(issue.broken_commit, Some(commit));
    failure.repair = Some("t.2".into());
    let cap = ignite_core::tipround::shared::MAX_OBSTACLES;
    assert_eq!(issue.omitted_obstacles as usize, 236_933 - cap);
    assert_eq!(issue.obstacles[cap..], [infra, failure]);
    let (details, key): (String, String) = conn
        .query_row(
            "SELECT details, failure_signature FROM incidents WHERE state='active'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert!(details.len() < 12 * 1024 && key.len() < 100);

    load_legacy(&conn, &details, &legacy);
    let reply = apply(&mut conn, &Command::Recovery, now).unwrap();
    assert!(serde_json::to_vec(&reply).unwrap().len() < 12 * 1024);
    assert_eq!(reply.recovery.unwrap(), issue);
    assert_eq!(status(&conn).unwrap().unwrap().recovery.unwrap(), issue);
}

fn load_legacy(conn: &Connection, details: &str, legacy: &str) {
    // Simulate a pre-upgrade row, including the absence of both new counts.
    let mut old: serde_json::Value = serde_json::from_str(details).unwrap();
    old.as_object_mut().unwrap().remove("pending_missing");
    old["view"]
        .as_object_mut()
        .unwrap()
        .remove("missing_results");
    old.as_object_mut().unwrap().remove("pending_omitted");
    old["view"]
        .as_object_mut()
        .unwrap()
        .remove("omitted_obstacles");
    old["view"]["obstacles"] = serde_json::json!([]);
    let old = old
        .to_string()
        .replace("\"obstacles\":[]", &format!("\"obstacles\":{legacy}"));
    conn.execute(
        "UPDATE incidents SET details=?1 WHERE state='active'",
        [old],
    )
    .unwrap();
}

#[test]
fn revert_first_probes_are_admitted_past_budget_and_incidents_track_one_stall() {
    let mut conn = open_in_memory().unwrap();
    setup(&conn);
    let mut p = policy(&conn).unwrap().unwrap();
    p.candidate.revert_first = true;
    publish(&conn, &p).unwrap();
    let now = Timestamp::EPOCH;
    let first = sha("bbbb");
    accept(&conn, &first, now, true).unwrap();
    assert_eq!(
        poll(&mut conn, Os::Macos, &["bbbb"], 0.0),
        Some(first.clone())
    );

    // Exhaust the 1-minute candidate CPU allowance with build records.
    conn.execute(
        "INSERT INTO records(machine,verb,class,queued_s,wall_s,cpu_s,peak_mb,ignite,at)
         VALUES('a','build','tip',0,60,120,0,'aaaa','now')",
        [],
    )
    .unwrap();
    let probe = Command::Probe {
        platform: Os::Macos,
        checks: vec![CheckName::new("unit:a").unwrap()],
    };
    let reply = apply(&mut conn, &probe, now).unwrap();
    assert_eq!(reply.admitted, 1);
    assert!(reply.shortfall.is_none());

    // Three rounds on the same oldest outstanding landing with three different
    // failure signatures must update one incident row (no superseded rows) and
    // never store a machine name as the owner.
    let checks = ["unit:first", "unit:second", "unit:third"];
    let mut history = Vec::new();
    for (i, check_name) in checks.iter().enumerate() {
        let sha_str = match i {
            0 => "bbbb",
            1 => "cccc",
            _ => "dddd",
        };
        let commit = sha(sha_str);
        if i > 0 {
            accept(&conn, &commit, now.plus_seconds(i as f64 * 60.0), true).unwrap();
        }
        history.push(sha_str);
        if i > 0 {
            assert_eq!(
                poll(&mut conn, Os::Macos, &history, i as f64 * 60.0),
                Some(commit.clone())
            );
        }
        let issue = incidents::current(&conn).unwrap().unwrap();
        assert_eq!(issue.view.owner, None);
        apply(
            &mut conn,
            &Command::Blocked {
                commit: commit.clone(),
                platform: Os::Macos,
                broken_build: false,
                obstacles: vec![Obstacle {
                    check: CheckName::new(*check_name).unwrap(),
                    cause: "failed check".into(),
                    inputs: Vec::new(),
                    infrastructure: false,
                    broken_green: false,
                    repair: None,
                }],
                omitted: 0,
            },
            now.plus_seconds(i as f64 * 60.0 + 10.0),
        )
        .unwrap();
        apply(
            &mut conn,
            &Command::Finished {
                commit,
                platform: Os::Linux,
                broken_build: false,
            },
            now.plus_seconds(i as f64 * 60.0 + 15.0),
        )
        .unwrap();
    }
    let rows: Vec<(String, Option<String>, i64)> = conn
        .prepare(
            "SELECT state, owner, empty_rounds FROM incidents
             WHERE oldest_outstanding_landing = ?1",
        )
        .unwrap()
        .query_map([first.as_str()], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })
        .unwrap()
        .map(std::result::Result::unwrap)
        .collect();
    assert_eq!(rows, vec![("active".to_owned(), None, 3)]);
}
