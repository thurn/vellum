use super::*;
use ignite_core::ids::{CheckName, Commit, InputHash, MachineId, RecordId};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::{
    FoundBy, NewResult, RegressionReport, ResultCost, ResultKey, TipCheckFailures,
};
use ignite_store::hub::{self, results};

fn insert_record(
    conn: &Connection,
    id: i64,
    machine: &str,
    ticket: Option<&str>,
    verb: &str,
    commit_sha: Option<&str>,
    at: Timestamp,
) {
    conn.execute(
        "INSERT INTO records
           (id, machine, ticket, verb, class, queued_s, wall_s, cpu_s, peak_mb,
            outcome, commit_sha, ignite, at)
         VALUES (?1, ?2, ?3, ?4, 'agent', 0.0, 1.0, 1.0, 10, 'pass', ?5, 'test', ?6)",
        params![id, machine, ticket, verb, commit_sha, at.to_string()],
    )
    .unwrap();
}

fn store_result(
    conn: &mut Connection,
    key: ResultKey,
    outcome: Outcome,
    machine: &str,
    record: u64,
    at: Timestamp,
) {
    results::store(
        conn,
        &[NewResult {
            key,
            outcome,
            machine: MachineId::new(machine).unwrap(),
            record: RecordId(record),
            output: None,
            tail: (outcome == Outcome::Fail).then(|| "failed".to_owned()),
            cost: ResultCost::default(),
            areas: Vec::new(),
            stage: None,
        }],
        at,
    )
    .unwrap();
}

fn seed_tip_regression(
    conn: &mut Connection,
    tip: &Commit,
    good: &Commit,
    key: &ResultKey,
    machine: &str,
    tip_seen: Timestamp,
) -> String {
    store_result(conn, key.clone(), Outcome::Fail, machine, 1, tip_seen);
    tips::seen(conn, tip.as_str(), tip_seen).unwrap();
    tips::note_check_failures(
        conn,
        &TipCheckFailures {
            commit: tip.clone(),
            checks: vec![key.clone()],
        },
    )
    .unwrap();
    let report = RegressionReport {
        check: key.check.clone(),
        first_bad: tip.clone(),
        last_good: good.clone(),
        caused_by: None,
        output: "failed".to_owned(),
        suspects: Vec::new(),
        platform: key.platform,
        search: None,
        found_by: FoundBy::TipVerification,
        detected_at: Some(tip.clone()),
    };
    let author = crate::upkeep::filing::Author {
        actor: machine,
        machine,
    };
    let (ticket, _) = crate::upkeep::regressions::file(conn, author, &report, tip_seen).unwrap();
    ticket
}

#[test]
fn close_refusal_blocks_closing_regression_under_unrun_tip_key() {
    let mut conn = hub::open_in_memory().unwrap();
    let now = Timestamp::parse("2026-12-13T22:00:00Z").unwrap();
    let tip = Commit::new("f163dc9620000000000000000000000000000000").unwrap();
    let good = Commit::new("aaaa000000000000000000000000000000000000").unwrap();
    let check = CheckName::new("oracle:baloth").unwrap();
    let cygnus_key = ResultKey {
        check: check.clone(),
        hash: InputHash::new("0".repeat(64)).unwrap(),
        platform: None,
    };
    let mac_key = ResultKey {
        check,
        hash: InputHash::new("2".repeat(64)).unwrap(),
        platform: None,
    };

    let ticket = seed_tip_regression(&mut conn, &tip, &good, &cygnus_key, "m-cygnus", now);

    // m-mac runs the same check under a different key and passes, never running cygnus_key.
    store_result(&mut conn, mac_key, Outcome::Pass, "m-mac", 2, now);

    let refusal = close_refusal(&conn, &ticket, "m-mac")
        .unwrap()
        .expect("must refuse closing when closer never ran the tip's failing key");
    assert!(refusal.contains("oracle:baloth"), "{refusal}");
    assert!(refusal.contains("000000000000"), "{refusal}");
    assert!(refusal.contains("m-cygnus"), "{refusal}");

    // Once m-mac runs the exact failing key and it passes, closing is allowed.
    store_result(&mut conn, cygnus_key, Outcome::Pass, "m-mac", 3, now);
    assert_eq!(close_refusal(&conn, &ticket, "m-mac").unwrap(), None);
}

#[test]
fn close_refusal_allows_closing_when_newer_landing_passed() {
    let mut conn = hub::open_in_memory().unwrap();
    let before_tip = Timestamp::parse("2026-12-14T20:00:00Z").unwrap();
    let tip_seen = Timestamp::parse("2026-12-14T21:00:00Z").unwrap();
    let after_tip = Timestamp::parse("2026-12-14T21:50:00Z").unwrap();
    let older_commit = Commit::new("aaaa000000000000000000000000000000000000").unwrap();
    let tip = Commit::new("dc8239fb1b000000000000000000000000000000").unwrap();
    let unlanded = Commit::new("9999000000000000000000000000000000000000").unwrap();
    let newer_landed = Commit::new("fb159e7175000000000000000000000000000000").unwrap();
    let check = CheckName::new("rust:render").unwrap();
    let tip_key = ResultKey {
        check: check.clone(),
        hash: InputHash::new("4".repeat(64)).unwrap(),
        platform: None,
    };
    let ticket = seed_tip_regression(
        &mut conn,
        &tip,
        &older_commit,
        &tip_key,
        "m-cygnus",
        tip_seen,
    );

    // Passes on an older landed commit, on the same failing tip, or on an unlanded local
    // commit must not bypass close_refusal.
    ignite_store::hub::candidate_round::accept(&conn, &older_commit, before_tip, false).unwrap();
    for (record_id, hash_char, commit, at) in [
        (2, "1", &older_commit, before_tip),
        (3, "2", &tip, after_tip),
        (4, "3", &unlanded, after_tip),
    ] {
        insert_record(
            &conn,
            record_id,
            "m-mac",
            None,
            "test",
            Some(commit.as_str()),
            at,
        );
        let key = ResultKey {
            check: check.clone(),
            hash: InputHash::new(hash_char.repeat(64)).unwrap(),
            platform: None,
        };
        store_result(&mut conn, key, Outcome::Pass, "m-mac", record_id as u64, at);
    }
    assert!(
        close_refusal(&conn, &ticket, "m-mac").unwrap().is_some(),
        "older landing, same-tip mismatch, and unlanded commit must still refuse"
    );

    // Once a newer commit lands and has a passing result for the check, closing is allowed.
    ignite_store::hub::candidate_round::accept(&conn, &newer_landed, after_tip, true).unwrap();
    insert_record(
        &conn,
        5,
        "m-mac",
        None,
        "test",
        Some(newer_landed.as_str()),
        after_tip,
    );
    let newer_key = ResultKey {
        check,
        hash: InputHash::new("5".repeat(64)).unwrap(),
        platform: None,
    };
    store_result(&mut conn, newer_key, Outcome::Pass, "m-mac", 5, after_tip);
    assert_eq!(close_refusal(&conn, &ticket, "m-mac").unwrap(), None);
}

#[test]
fn close_refusal_respects_platform_and_allows_newer_landing_gate_pass() {
    let mut conn = hub::open_in_memory().unwrap();
    let tip_seen = Timestamp::parse("2026-12-14T21:00:00Z").unwrap();
    let after_tip = Timestamp::parse("2026-12-14T21:50:00Z").unwrap();
    let good = Commit::new("aaaa000000000000000000000000000000000000").unwrap();
    let tip = Commit::new("dc8239fb1b000000000000000000000000000000").unwrap();
    let newer_landed = Commit::new("fb159e7175000000000000000000000000000000").unwrap();
    let check = CheckName::new("client:layout").unwrap();
    let tip_key = ResultKey {
        check: check.clone(),
        hash: InputHash::new("6".repeat(64)).unwrap(),
        platform: Some(Os::Macos),
    };
    let ticket = seed_tip_regression(&mut conn, &tip, &good, &tip_key, "m-mac-1", tip_seen);

    // Another ticket lands after tip_seen; its landing-gate run has verb='land' and null
    // commit_sha. A pass on Linux must not satisfy a macOS regression.
    conn.execute(
        "INSERT INTO tickets
           (id, title, body, type, priority, status, labels, created_by, created_at,
            updated_at, version, landed_at, landed)
         VALUES ('FIX01', 'fix', '', 'bug', 2, 'closed', '[]', 'm-linux', ?1, ?1, 1, ?1, ?2)",
        params![
            after_tip.to_string(),
            json!({ "commits": [newer_landed.as_str()] }).to_string(),
        ],
    )
    .unwrap();
    insert_record(&conn, 2, "m-linux", Some("FIX01"), "land", None, after_tip);
    let linux_key = ResultKey {
        check: check.clone(),
        hash: InputHash::new("7".repeat(64)).unwrap(),
        platform: Some(Os::Linux),
    };
    store_result(&mut conn, linux_key, Outcome::Pass, "m-linux", 2, after_tip);
    assert!(
        close_refusal(&conn, &ticket, "m-mac-2").unwrap().is_some(),
        "passing on Linux must not satisfy a macOS failure"
    );

    // Once the newer landing's gate passes on macOS, closing is allowed.
    insert_record(&conn, 3, "m-mac-2", Some("FIX01"), "land", None, after_tip);
    let macos_key = ResultKey {
        check,
        hash: InputHash::new("8".repeat(64)).unwrap(),
        platform: Some(Os::Macos),
    };
    store_result(&mut conn, macos_key, Outcome::Pass, "m-mac-2", 3, after_tip);
    assert_eq!(close_refusal(&conn, &ticket, "m-mac-2").unwrap(), None);
}
