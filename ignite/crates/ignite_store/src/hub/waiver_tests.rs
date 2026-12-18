use super::*;
use crate::hub::tip_coverage::waiver;
use ignite_core::tipround::waiver::{Change, Missing};

fn setup_native() -> (Connection, Timestamp, MachineId, Commit, Change) {
    let mut conn = open_in_memory().unwrap();
    setup(&conn);
    let mut config = policy(&conn).unwrap().unwrap();
    config.native.insert("smoke".to_owned(), [Os::Macos].into());
    publish(&conn, &config).unwrap();
    conn.execute_batch(
        "INSERT INTO machines (id,name,os,cores,memory_mb,families,version,last_seen)
        VALUES('m-1','a','linux',4,4096,'[]','aaaa','2026-01-01T00:00:00.000Z'),
              ('m-2','b','macos',4,4096,'[]','aaaa','2026-01-01T00:00:00.000Z');",
    )
    .unwrap();
    let now = Timestamp::EPOCH.plus_seconds(3_600.0);
    conn.execute(
        "UPDATE machines SET last_seen=?1 WHERE name='b'",
        [Timestamp::EPOCH.to_string()],
    )
    .unwrap();
    let commit = sha("bbbb");
    accept(&conn, &commit, now, true).unwrap();
    assert_eq!(
        poll(&mut conn, Os::Linux, &["bbbb"], 3600.0),
        Some(commit.clone())
    );
    let change = Change {
        platform: Os::Macos,
        scope: "smoke".to_string(),
        clear: false,
        hours: Some(1),
        reason: Some("hardware unavailable".into()),
    };
    (conn, now, MachineId::new("m-1").unwrap(), commit, change)
}

#[test]
fn only_the_current_attempt_can_use_a_still_needed_and_unexpired_grant() {
    let (mut conn, now, host, commit, change) = setup_native();
    let grant = waiver::change(&mut conn, &change, "operator", now)
        .unwrap()
        .unwrap();
    assert_eq!(grant.actor, "operator");
    let begin = Command::Begin {
        commit: commit.clone(),
        platform: Os::Linux,
    };
    let prior = apply_by(&mut conn, &host, &begin, now).unwrap();
    let current = apply_by(&mut conn, &host, &begin, now).unwrap();
    assert_eq!(current.waivers.as_slice(), std::slice::from_ref(&grant));
    let confirm = |serial, family: &str| Command::Attempt {
        serial,
        request: Box::new(Command::Confirm {
            commit: commit.clone(),
            platform: Os::Linux,
            uncached: vec![],
            advisories: vec![],
            nightly: vec![],
            waived: vec![Missing {
                grant: grant.id,
                platform: Os::Macos,
                family: family.into(),
                key: None,
            }],
        }),
    };
    let serial = current.serial.unwrap();
    assert!(
        apply_by(
            &mut conn,
            &host,
            &confirm(prior.serial.unwrap(), "smoke"),
            now
        )
        .is_err()
    );
    assert!(apply_by(&mut conn, &host, &confirm(serial, "other"), now).is_err());
    let request = confirm(serial, "smoke");
    let receipt = apply_by(&mut conn, &host, &request, now)
        .unwrap()
        .waiver_confirmation
        .unwrap();
    assert!(waiver::promoted(&conn, &host, &sha("cccc"), receipt).is_err());
    assert!(waiver::active(&conn, grant.expires_at).unwrap().is_empty());
    assert!(apply_by(&mut conn, &host, &request, grant.expires_at).is_err());
    let clear = Change {
        clear: true,
        hours: None,
        reason: None,
        ..change.clone()
    };
    waiver::change(&mut conn, &clear, "operator", now).unwrap();
    assert!(apply_by(&mut conn, &host, &request, now).is_err());
    let replacement = waiver::change(&mut conn, &change, "operator", now)
        .unwrap()
        .unwrap();
    assert_ne!(replacement.id, grant.id);
    assert!(apply_by(&mut conn, &host, &request, now).is_err());
    // The report of an already authorized push can arrive after expiration.
    waiver::promoted(&conn, &host, &commit, receipt).unwrap();
    assert_eq!(
        conn.query_row("SELECT COUNT(*) FROM waived_promotions", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        1
    );
}

#[test]
fn an_online_host_or_a_scheduled_family_cannot_excuse_a_candidate_contract() {
    let (mut conn, now, _, _, change) = setup_native();
    for actor in ["cli-codex-1", "cloud-2", "daemon", "ignite-upkeep"] {
        assert!(waiver::change(&mut conn, &change, actor, now).is_err());
    }
    for scope in ["*", "other"] {
        assert!(
            waiver::change(
                &mut conn,
                &Change {
                    scope: scope.to_owned(),
                    ..change.clone()
                },
                "operator",
                now
            )
            .is_err()
        );
    }
    let config = policy(&conn).unwrap().unwrap();
    let schedule = ignite_core::tipround::native::Schedule {
        family: "nightly".into(),
        platform: Os::Macos,
        host: Some("b".into()),
        hours: 6,
        cloud: false,
        reserved: false,
        cpu_minutes: None,
    };
    publish_schedules(&conn, &config, &[schedule], now).unwrap();
    let scheduled = waiver::change(
        &mut conn,
        &Change {
            scope: "nightly".into(),
            ..change.clone()
        },
        "operator",
        now,
    )
    .unwrap()
    .unwrap();
    assert!(scheduled.scheduled);
    assert!(waiver::available(&conn, now).unwrap().is_empty());
    assert!(
        crate::hub::tip_coverage::native::active(&conn).unwrap()[0]
            .verified
            .is_none()
    );
    let grant = waiver::change(&mut conn, &change, "operator", now)
        .unwrap()
        .unwrap();
    assert_eq!(waiver::available(&conn, now).unwrap(), [grant]);
    conn.execute(
        "UPDATE machines SET last_seen=?1 WHERE name='b'",
        [now.to_string()],
    )
    .unwrap();
    assert!(waiver::available(&conn, now).unwrap().is_empty());
    assert!(waiver::change(&mut conn, &change, "operator", now).is_err());
}
