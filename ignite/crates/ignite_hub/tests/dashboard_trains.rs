//! The release train pages, rendered from a hub with one train that verified on Linux, failed a
//! check and went to repair.

use rusqlite::{Connection, Transaction, TransactionBehavior};

use ignite_core::config::Os;
use ignite_core::ids::{CheckName, Commit, InputHash};
use ignite_core::protocol::hub::ResultKey;
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::{
    Evidence, LandingGroup, Mutation, Operation, Phase, RoundOutcome,
};
use ignite_hub::dashboard::serve::{Site, serve_with};
use ignite_hub::routes::Request;
use ignite_store::hub::{self, train};

const NOW: &str = "2026-12-16T12:00:00.000Z";

fn at(minutes: f64) -> Timestamp {
    Timestamp::parse("2026-12-16T08:00:00.000Z")
        .unwrap()
        .plus_seconds(minutes * 60.0)
}

fn sha(text: &str) -> Commit {
    Commit::new(text).unwrap()
}

fn key(check: &str) -> ResultKey {
    ResultKey {
        check: CheckName::new(check).unwrap(),
        hash: InputHash::new("a".repeat(64)).unwrap(),
        platform: Some(Os::Linux),
    }
}

fn write(conn: &mut Connection, f: impl FnOnce(&Transaction<'_>) -> ignite_store::Result<()>) {
    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .unwrap();
    f(&tx).unwrap();
    tx.commit().unwrap();
}

/// Train 1, cut at 8:00 AM UTC with one landing of ticket T1, verifying from 8:05 and repairing
/// from 9:00 after `lint:x` failed on Linux. Two rounds ran; `unit:b` has no verdict, and
/// `unit:c` and `unit:d` were deferred past the verification budget.
fn seeded() -> Connection {
    seeded_with(None)
}

/// [`seeded`], with a published policy whose `[train] deadline_minutes` is `deadline`.
fn seeded_with(deadline: Option<u32>) -> Connection {
    let mut conn = hub::open_in_memory().unwrap();
    conn.execute_batch(
        "INSERT INTO tickets (id, parent, title, type, status, labels, notes, created_at,
                              updated_at, created_by, version) VALUES
           ('T1', NULL, 'Teach the cut a trick', 'task', 'closed', '[]', '',
            '2026-12-16T07:00:00.000Z', '2026-12-16T07:00:00.000Z', 'x', 1);
         INSERT INTO machines (id, name, os, cores, memory_mb, families, version, last_seen)
           VALUES ('m-1', 'linuxbox', 'linux', 8, 16384, '[]', 'abc1234', '2026-12-16T11:00:00.000Z');",
    )
    .unwrap();
    if let Some(minutes) = deadline {
        publish_deadline(&conn, minutes);
    }
    let group = LandingGroup {
        receipt: sha("cccc"),
        accepted_at: at(-30.),
        commits: vec![sha("cccc")],
        tickets: vec![("T1".parse().unwrap(), None)],
        dependents: vec![],
    };
    write(&mut conn, |tx| {
        let pin = train::start(tx, &sha("aaaa"), at(0.), &sha("bbbb"), &[group], at(0.))?.pin;
        let writer = "m-1".parse().unwrap();
        let cut = Mutation {
            lease: train::claim(tx, &pin, &Operation::Cut, &writer, at(5.), at(6.))?,
            operation: Operation::Cut,
            expected_ref: None,
            target: sha("bbbb"),
        };
        let _ = train::intent(tx, &cut, at(5.))?;
        let _ = train::observe(tx, &cut.lease, &cut.id(), Some(&sha("bbbb")), at(5.))?;
        let verify = Operation::Verify(Os::Linux);
        let lease = train::claim(tx, &pin, &verify, &writer, at(10.), at(70.))?;
        let round = |start, end| RoundOutcome {
            pin: pin.clone(),
            platform: Os::Linux,
            started_at: at(start),
            ended_at: at(end),
            ran: 2,
            cached: 1,
            verdicts: 2,
            error: None,
            waiting: None,
        };
        train::save_round(tx, &round(10., 20.))?;
        train::save_evidence(
            tx,
            &lease,
            &Evidence {
                pin: pin.clone(),
                platform: Os::Linux,
                policy_hash: InputHash::new("c".repeat(64)).unwrap(),
                listing_complete: true,
                required: vec![key("unit:a"), key("unit:b"), key("lint:x")],
                passed: vec![key("unit:a")],
                failed: vec![key("lint:x")],
                dropped_witnesses: vec![],
                deferred: vec![key("unit:c"), key("unit:d")],
                incomplete: Vec::new(),
                failed_listings: Vec::new(),
                listing_failures: std::collections::BTreeMap::new(),
            },
            at(30.),
        )?;
        train::save_round(tx, &round(25., 35.))?;
        train::set_phase(tx, &lease, Phase::Repairing, at(60.))
    });
    conn
}

/// Publishes a train policy verified by `m-1` on Linux, with `deadline_minutes`.
fn publish_deadline(conn: &Connection, minutes: u32) {
    use ignite_core::config::Candidate;
    use ignite_core::tipround::shared::Policy;
    use ignite_core::tipround::shared::train::{Settings, VERSION};

    conn.execute("UPDATE machines SET train_version=?1", [VERSION])
        .unwrap();
    hub::candidate_round::publish(
        conn,
        &Policy {
            candidate: Candidate {
                enabled: true,
                canonical_hosts: [(Os::Linux, "linuxbox".into())].into(),
                ..Candidate::default()
            },
            train_version: Some(VERSION),
            train: Some(Settings {
                reference: "refs/builds/cut".into(),
                interval_hours: 6,
                defer_after_minutes: 30,
                switch_off_unattributed: true,
                repair_after_verdicts: false,
                repair_silent_minutes: 0,
                deadline_minutes: minutes,
                helpers: Vec::new(),
            }),
            ..Policy::default()
        },
    )
    .unwrap();
}

fn get(conn: &Connection, path: &str) -> (u16, String) {
    let request = Request {
        method: "GET".to_owned(),
        path: path.to_owned(),
        query: Vec::new(),
        writer: None,
        body: Vec::new(),
        headers: Vec::new(),
    };
    let site = Site {
        project: "proj",
        ..Site::default()
    };
    let response = serve_with(conn, &request, &site, Timestamp::parse(NOW).unwrap())
        .unwrap_or_else(|| panic!("no dashboard route for {path}"));
    (response.status, String::from_utf8(response.body).unwrap())
}

fn page(conn: &Connection, path: &str) -> String {
    let (status, body) = get(conn, path);
    assert_eq!(status, 200, "{path}");
    body
}

#[test]
fn the_trains_page_lists_each_train_with_what_it_carried_and_what_failed() {
    let conn = seeded();
    let body = page(&conn, "/trains");
    assert!(body.contains("Hours in each phase"), "the chart is drawn");
    assert!(
        body.contains("href=\"/trains/1\""),
        "the train links to its page"
    );
    assert!(body.contains("Repairing"), "the train's state is shown");
    // 1 landing, 1 ticket, 1 generation, 1 failed check, 0 repairs, 0 deferred.
    let row = body.split("href=\"/trains/1\"").nth(1).unwrap();
    let cells: Vec<&str> = row
        .split("<td class=\"c-num\">")
        .skip(1)
        .map(|cell| cell.split('<').next().unwrap())
        .collect();
    assert_eq!(cells, ["1", "1", "1", "1", "0", "0"]);
    assert!(
        page(&conn, "/").contains("href=\"/trains\""),
        "the nav links to it"
    );
}

/// Upkeep measured each family's oldest `master` verdict: `unit:old` last ran 30 hours before
/// the measurement, past the day a deferred check may wait, and `lint:y` an hour before it.
#[test]
fn the_trains_page_marks_a_family_whose_oldest_master_verdict_is_over_a_day_old() {
    let conn = seeded();
    for (check, family, hours) in [("unit:old", "unit", 30.0), ("lint:y", "lint", 1.0)] {
        conn.execute(
            "INSERT INTO checks(name, family, kind, state, check_group)
             VALUES (?1, ?2, 'regression', 'on', '')",
            rusqlite::params![check, family],
        )
        .unwrap();
        let ran = Timestamp::parse(NOW)
            .unwrap()
            .plus_seconds(-hours * 3600.0)
            .to_string();
        conn.execute(
            "INSERT INTO results(check_name, hash, platform, outcome, machine, record, at,
               last_lookup) VALUES (?1, 'a', '', 'pass', 'm-1', 1, ?2, ?2)",
            rusqlite::params![check, ran],
        )
        .unwrap();
    }
    ignite_store::hub::verdict_ages::refresh(&conn, Timestamp::parse(NOW).unwrap()).unwrap();
    let body = page(&conn, "/trains");
    let section = body
        .split("Oldest master verdict by family")
        .nth(1)
        .unwrap();
    let old = section.find("unit:old").unwrap();
    let recent = section.find("lint:y").unwrap();
    assert!(old < recent, "the oldest family comes first");
    assert!(section[..old].contains("Over a day"), "{section}");
    assert!(section[old..].contains("Within a day"), "{section}");
}

#[test]
fn a_train_page_shows_its_phases_rounds_and_checks_by_family() {
    let conn = seeded();
    let body = page(&conn, "/trains/1");
    // Times are Pacific: 8:05 AM UTC is 12:05 AM in December.
    assert!(
        body.contains("Wed Dec 16 12:05 AM"),
        "the cut's push starts verification"
    );
    assert!(
        body.contains("linux rounds"),
        "the platform's rounds have a lane"
    );
    assert!(body.contains("lint:x"), "the failed check is named");
    assert!(
        body.contains("3 required · 1 passed · 1 failed · 1 without a verdict · 2 deferred"),
        "the platform's counts include the deferred checks"
    );
    assert!(
        body.contains("href=\"/trains/1/1/linux/unit\""),
        "each family links to its checks"
    );
    assert!(
        body.contains("Teach the cut a trick"),
        "the landing names its ticket"
    );
    // Both rounds are listed, though the status keeps only the last.
    let rounds = body.split("Rounds").nth(1).unwrap();
    let rounds = rounds.split("Journal").next().unwrap();
    assert_eq!(rounds.matches("<tr>").count(), 3, "a header and two rounds");
}

#[test]
fn a_train_journal_names_a_check_switched_off_at_the_end_of_the_repair_window() {
    use ignite_store::hub::train::switch_offs::{self, SwitchOff};

    let mut conn = seeded();
    let pin = train::status(&conn).unwrap().active.unwrap().pin;
    write(&mut conn, |tx| {
        switch_offs::record(
            tx,
            &SwitchOff {
                check: CheckName::new("lint:x").unwrap(),
                result: key("lint:x"),
                pin,
                ticket: Some("T2".parse().unwrap()),
                reason: "No fix of this check has changed product behavior.".into(),
                at: at(90.),
            },
        )
    });
    let body = page(&conn, "/trains/1");
    let journal = body.split("Journal").nth(1).unwrap();
    assert!(journal.contains("Switched off"), "{journal}");
    assert!(journal.contains("lint:x"), "the check is named");
    assert!(
        journal.contains("No fix of this check has changed product behavior."),
        "the reason is given"
    );
}

#[test]
fn a_family_page_lists_every_check_with_its_verdict() {
    let conn = seeded();
    let body = page(&conn, "/trains/1/1/linux/unit");
    let missing = body.find("unit:b").unwrap();
    let passed = body.find("unit:a").unwrap();
    assert!(
        missing < passed,
        "a check without a verdict comes before a pass"
    );
    assert!(body.contains("No verdict") && body.contains("Passed"));
    assert!(!body.contains("lint:x"), "other families are left out");
    assert!(
        body.contains("2 deferred checks of this family"),
        "the family's deferred checks are counted"
    );
    assert!(
        !body.contains("unit:c"),
        "a deferred check is not an obligation"
    );
}

#[test]
fn an_unknown_train_or_family_is_not_found() {
    let conn = seeded();
    assert_eq!(get(&conn, "/trains/9").0, 404);
    assert_eq!(get(&conn, "/trains/1/7/linux/unit").0, 404);
}

#[test]
fn a_train_page_shows_its_elapsed_time_against_its_deadline() {
    let conn = seeded_with(Some(150));
    let body = page(&conn, "/trains/1");
    let facts = body.split("Deadline").nth(1).expect("a deadline fact");
    // Cut at 12:00 AM Pacific and still repairing at 4:00 AM, with a deadline of 2:30 AM.
    assert!(facts.contains("Wed Dec 16 2:30 AM"), "{facts}");
    assert!(facts.contains("past it by"), "{facts}");

    let without = page(&seeded(), "/trains/1");
    assert!(
        without.contains("Deadline"),
        "the fact is there with no deadline"
    );
    assert!(!without.contains("past it by"));
}

#[test]
fn a_train_journal_says_why_each_generation_began() {
    let mut conn = seeded();
    let pin = train::status(&conn).unwrap().active.unwrap().pin;
    write(&mut conn, |tx| {
        let writer = "m-1".parse().unwrap();
        train::switch_offs::recut(tx, &pin, &writer, "every failure was switched off", at(95.))
            .map(|_| ())
    });
    let body = page(&conn, "/trains/1");
    let journal = body.split("Journal").nth(1).unwrap();
    assert!(journal.contains("Generation 2 began"), "{journal}");
    assert!(
        journal.contains("every failure was switched off"),
        "the cause is given: {journal}"
    );
}

#[test]
fn a_train_journal_shows_how_long_each_step_of_the_join_took() {
    let conn = seeded();
    conn.execute(
        "INSERT INTO train_join_steps(train,generation,step,at)
         VALUES (1,1,'\"gate\"',?1), (1,1,'\"push\"',?2)",
        [at(100.).to_string(), at(220.).to_string()],
    )
    .unwrap();
    let body = page(&conn, "/trains/1");
    let journal = body.split("Journal").nth(1).unwrap();
    let gate = journal.split("running the staging gate").nth(1).unwrap();
    assert!(gate.contains("· 2"), "{gate}");
    let push = journal.split("pushing to staging").nth(1).unwrap();
    assert!(push.contains("not finished"), "{push}");
}

#[test]
fn the_trains_pages_name_the_adaptation_a_train_owes() {
    use ignite_core::tipround::shared::train::{OwedAdaptation, OwedState, TrainId};

    let conn = seeded();
    let mut record = train::status(&conn).unwrap().active.unwrap();
    record.owed = vec![OwedAdaptation {
        train: TrainId(7),
        source: sha("dddd"),
        ticket: "ADAPT".parse().unwrap(),
        checks: vec![key("unit:fixed")],
        state: OwedState::Open,
    }];
    conn.execute(
        "UPDATE train_records SET record_json=?1",
        [serde_json::to_string(&record).unwrap()],
    )
    .unwrap();
    assert!(page(&conn, "/trains").contains("owes ADAPT"));
    let body = page(&conn, "/trains/1");
    assert!(body.contains("Owes adaptation ADAPT of train 7"), "{body}");
    assert!(
        body.contains("The train can repair failures independently."),
        "{body}"
    );
    assert!(body.contains("It must pass unit:fixed."), "{body}");
}
