use super::*;
use crate::hub::tip_coverage::{native, rotation};

#[test]
fn only_current_attempts_select_checks_for_an_immutable_promoted_nightly_run() {
    let mut db = open_in_memory().unwrap();
    setup(&db);
    let mut policy = policy(&db).unwrap().unwrap();
    policy.rotation.insert("unit".into());
    policy.protected = Some(["unit:required".to_owned()].into());
    publish(&db, &policy).unwrap();
    let now = Timestamp::EPOCH;
    let commit = sha("bbbb");
    let platform = Os::Linux;
    accept(&db, &commit, now, true).unwrap();
    assert_eq!(poll(&mut db, platform, &["bbbb"], 1.), Some(commit.clone()));
    let begin = |db: &mut Connection| {
        apply(
            db,
            &Command::Begin {
                commit: commit.clone(),
                platform,
            },
            now,
        )
        .unwrap()
        .serial
        .unwrap()
    };
    let original = begin(&mut db);
    let serial = begin(&mut db);
    let key = |name: &str| ResultKey {
        check: CheckName::new(name).unwrap(),
        hash: InputHash::new("a".repeat(64)).unwrap(),
        platform: Some(platform),
    };
    let defer = |serial, keys| Command::Attempt {
        serial,
        request: Box::new(Command::Nightly {
            commit: commit.clone(),
            platform,
            checks: keys,
        }),
    };
    let selected = vec![key("unit:low")];
    assert!(apply(&mut db, &defer(original, selected.clone()), now).is_err());
    assert!(apply(&mut db, &defer(serial, vec![key("unit:required")]), now).is_err());
    let out = apply(&mut db, &defer(serial, selected.clone()), now).unwrap();
    assert_eq!(out.nightly.as_ref(), Some(&selected));
    let retry = apply(&mut db, &defer(serial, vec![key("unit:another")]), now).unwrap();
    assert_eq!(retry.nightly, out.nightly);
    assert!(native::active(&db).unwrap().is_empty());
    rotation::promoted(&db, &commit, now).unwrap();
    let mut row = native::active(&db).unwrap().pop().unwrap();
    assert!(row.rotation);
    rotation::assign(&db, &mut row).unwrap();
    assert_eq!(row.selected, [key("unit:low").check]);
    assert_eq!(row.target.as_ref(), Some(&commit));
    let rotations = std::mem::take(&mut policy.rotation);
    publish_dispatch(&db, &policy, &[], &rotations, now).unwrap();
    assert!(native::active(&db).unwrap()[0].rotation);
    assert!(apply(&mut db, &defer(serial, selected.clone()), now).is_err());
    publish(&db, &policy).unwrap();
    assert!(native::active(&db).unwrap().is_empty());
    assert!(apply(&mut db, &defer(serial, selected), now).is_err());
}

#[test]
fn a_harness_advisory_loses_authority_on_key_change_attempt_change_or_rollback() {
    let mut db = open_in_memory().unwrap();
    setup(&db);
    let mut policy = policy(&db).unwrap().unwrap();
    policy.rotation.insert("unit".into());
    policy.advisory_families.insert("unit".into());
    policy.protected = Some(BTreeSet::default());
    publish(&db, &policy).unwrap();
    let now = Timestamp::EPOCH;
    let commit = sha("bbbb");
    let platform = Os::Linux;
    accept(&db, &commit, now, true).unwrap();
    assert_eq!(poll(&mut db, platform, &["bbbb"], 1.), Some(commit.clone()));
    let begin = |db: &mut Connection| {
        apply(
            db,
            &Command::Begin {
                commit: commit.clone(),
                platform,
            },
            now,
        )
        .unwrap()
        .serial
        .unwrap()
    };
    let serial = begin(&mut db);
    let key = |c: &str| ResultKey {
        check: CheckName::new("unit:x").unwrap(),
        hash: InputHash::new(c.repeat(64)).unwrap(),
        platform: None,
    };
    let confirm = |serial, hash: &str| Command::Attempt {
        serial,
        request: Box::new(Command::Confirm {
            commit: commit.clone(),
            platform,
            advisories: vec![key(hash)],
            nightly: vec![],
            waived: vec![],
            uncached: vec![],
        }),
    };
    let note = Command::Attempt {
        serial,
        request: Box::new(Command::Harness {
            platform,
            commit: commit.clone(),
            faults: vec![ignite_core::tipround::shared::Harness {
                key: key("a"),
                detail: "oracle harness discrepancy".into(),
            }],
        }),
    };
    apply(&mut db, &note, now).unwrap();
    assert!(apply(&mut db, &confirm(serial, "a"), now).is_ok());
    assert!(apply(&mut db, &confirm(serial, "b"), now).is_err());
    let next = begin(&mut db);
    assert!(apply(&mut db, &confirm(next, "a"), now).is_err());
    assert!(apply(&mut db, &note, now).is_err());
    policy.advisory_families.clear();
    publish(&db, &policy).unwrap();
    assert!(apply(&mut db, &confirm(next, "a"), now).is_err());
}

#[test]
fn a_new_pin_releases_superseded_nightly_keys_without_losing_active_or_pending_work() {
    let db = open_in_memory().unwrap();
    setup(&db);
    let mut policy = policy(&db).unwrap().unwrap();
    policy.rotation.insert("unit".into());
    publish(&db, &policy).unwrap();
    let now = Timestamp::EPOCH;
    for prefix in ["aaaa", "bbbb", "cccc", "dddd", "eeee", "ffff"] {
        db.execute(
            "INSERT INTO nightly_rotation(prefix, family, platform, keys_json)
            VALUES (?1,'unit','linux','[]')",
            [prefix],
        )
        .unwrap();
        if prefix < "dddd" {
            rotation::promoted(&db, &sha(prefix), now).unwrap();
        }
    }
    db.execute(
        "UPDATE native_coverage SET snapshot=json_set(snapshot,'$.target','aaaa')
        WHERE family='unit' AND platform='linux'",
        [],
    )
    .unwrap();
    rotation::select(
        &db,
        &policy,
        &sha("ffff"),
        Some(&sha("eeee")),
        Os::Linux,
        &[],
    )
    .unwrap();
    let retained: String = db
        .query_row(
            "SELECT group_concat(prefix) FROM
        (SELECT prefix FROM nightly_rotation ORDER BY prefix)",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(retained, "aaaa,cccc,eeee,ffff");
    let mut row = native::active(&db).unwrap().pop().unwrap();
    rotation::assign(&db, &mut row).unwrap();
    assert_eq!(row.target, Some(sha("aaaa")));
    row.target = None;
    rotation::assign(&db, &mut row).unwrap();
    assert_eq!(row.target, Some(sha("cccc")));
}
