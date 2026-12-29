use std::collections::BTreeMap;

use ignite_core::ids::{CheckName, Commit, MachineId};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::Recheck;
use ignite_core::protocol::tickets::{Operation, Status, TicketFields};
use ignite_core::traits::Clock;
use ignite_store::hub::{self, tickets};

use super::{ExplorationFind, find, report};
use crate::upkeep::filing::{Change, UPKEEP};
use crate::upkeep::tests::{all_tickets, apply, start, ticket};

fn finding(family: &str, scenario: &str, output: &str) -> ExplorationFind {
    let check = format!("{family}:{scenario}");
    ExplorationFind {
        check: CheckName::new(&check).unwrap(),
        machine: MachineId::new("m-1").unwrap(),
        host: "jarvis".to_owned(),
        commit: Commit::new("abcd").unwrap(),
        replay: format!("ignite test {check}"),
        output: output.to_owned(),
        recheck: None,
    }
}

#[test]
fn exploration_limits_pending_tickets_and_keeps_each_replay() {
    let now = start().now();
    let mut conn = hub::open_in_memory().unwrap();
    let first = find(&mut conn, UPKEEP, &finding("fuzz", "17", "panic"), now).unwrap();
    assert_eq!(first.change, Change::Created);
    assert!(first.ticket.starts_with('A'));
    let other = finding("fuzz", "94", "wrong result");
    let second = find(&mut conn, UPKEEP, &other, now).unwrap();
    assert_eq!(second.ticket, first.ticket);
    assert_eq!(second.change, Change::Commented);
    assert_eq!(
        find(&mut conn, UPKEEP, &other, now).unwrap().change,
        Change::Unchanged
    );

    for family in ["drift", "oracle"] {
        let filed = find(&mut conn, UPKEEP, &finding(family, "1", "failed"), now).unwrap();
        assert_eq!(filed.change, Change::Created);
    }
    let extra = find(
        &mut conn,
        UPKEEP,
        &finding("simulation", "9", "mismatch"),
        now,
    )
    .unwrap();
    assert_eq!(extra.change, Change::Commented);
    assert_ne!(extra.ticket, first.ticket);
    let again = find(
        &mut conn,
        UPKEEP,
        &finding("simulation", "10", "timeout"),
        now,
    )
    .unwrap();
    assert_eq!(again.ticket, extra.ticket);
    assert_eq!(all_tickets(&conn, now).len(), 3);
    let mixed = ticket(&conn, &extra.ticket);
    assert!(mixed.labels.contains(&"found-by:simulation".to_owned()));
    assert_eq!(mixed.title, "Investigate exploration findings");
    assert_eq!(mixed.status, Status::PendingApproval);
    let comments = tickets::comments(&conn, &extra.ticket).unwrap();
    assert!(
        comments[0]
            .text
            .contains("replay: ignite test simulation:9")
    );
    assert!(
        comments[1]
            .text
            .contains("replay: ignite test simulation:10")
    );

    let filed = ticket(&conn, &first.ticket);
    assert_eq!(filed.priority, 2);
    assert_eq!(filed.labels, ["found-by:fuzz", "hub"]);
    assert!(filed.body.contains("replay: ignite test fuzz:17"));
    let comments = tickets::comments(&conn, &first.ticket).unwrap();
    assert_eq!(comments.len(), 1);
    assert!(comments[0].text.contains("replay: ignite test fuzz:94"));
    assert!(comments[0].text.contains("wrong result"));
}

#[test]
fn open_exploration_ticket_batches_until_claimed_then_blocks_next_batch() {
    let now = start().now();
    let mut conn = hub::open_in_memory().unwrap();
    let report = finding("fuzz", "17", "panic");
    let first = find(&mut conn, UPKEEP, &report, now).unwrap();
    apply(
        &mut conn,
        vec![Operation::Update {
            id: first.ticket.clone(),
            set: Some(TicketFields {
                status: Some(Status::Open),
                ..TicketFields::default()
            }),
            add_labels: Vec::new(),
            remove_labels: Vec::new(),
            set_meta: BTreeMap::new(),
            unset_meta: Vec::new(),
        }],
        now,
    );
    let repeat = find(&mut conn, UPKEEP, &report, now).unwrap();
    assert_eq!(repeat.ticket, first.ticket);
    assert_eq!(repeat.change, Change::Unchanged);

    // An unclaimed open ticket (e.g. opened by source_release) still absorbs new findings for its
    // family so bursts do not file a fresh ticket after every upkeep pass.
    let batched = find(
        &mut conn,
        UPKEEP,
        &finding("fuzz", "18", "wrong result"),
        now,
    )
    .unwrap();
    assert_eq!(batched.ticket, first.ticket);
    assert_eq!(batched.change, Change::Commented);

    // Once a worker claims the ticket, its scope stays fixed. A finding at the same commit files
    // nothing, since the worker replays on a newer commit. A finding at a newer commit starts one
    // follow-up ticket blocked by the active investigation, so later findings batch there.
    conn.execute(
        "UPDATE tickets SET status = 'in_progress', assignee = 'w-1', session = 'w-1'
         WHERE id = ?1",
        [&first.ticket],
    )
    .unwrap();
    let same_commit = find(
        &mut conn,
        UPKEEP,
        &finding("fuzz", "19", "another failure"),
        now,
    )
    .unwrap();
    assert_eq!(same_commit.ticket, first.ticket);
    assert_eq!(same_commit.change, Change::Unchanged);
    let mut newer = finding("fuzz", "19", "another failure");
    newer.commit = Commit::new("bcde").unwrap();
    let later = find(&mut conn, UPKEEP, &newer, now).unwrap();
    assert_eq!(later.change, Change::Created);
    assert_ne!(later.ticket, first.ticket);
    assert_eq!(ticket(&conn, &later.ticket).status, Status::PendingApproval);
    assert_eq!(tickets::comments(&conn, &first.ticket).unwrap().len(), 1);
    let blocked_by: Vec<String> = conn
        .prepare("SELECT dst FROM edges WHERE src = ?1")
        .unwrap()
        .query_map([&later.ticket], |row| row.get(0))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    assert_eq!(blocked_by, vec![first.ticket]);
}

/// One ticket that waited unclaimed took 2,098 findings, each a comment, and every machine's
/// mirror stored the whole ticket again at each.
#[test]
fn a_full_exploration_ticket_takes_no_more_findings_and_holds_no_slot() {
    let now = start().now();
    let mut conn = hub::open_in_memory().unwrap();
    let mut file = |family: &str, scenario: usize, output: &str| {
        let found = finding(family, &scenario.to_string(), output);
        find(&mut conn, UPKEEP, &found, now).unwrap()
    };
    let long = "x".repeat(1 << 20);
    let first = file("fuzz", 0, &long).ticket;
    for scenario in 1..50 {
        let filed = file("fuzz", scenario, &long);
        assert_eq!(
            (filed.ticket, filed.change),
            (first.clone(), Change::Commented)
        );
    }
    for scenario in 50..60 {
        let filed = file("fuzz", scenario, &long);
        assert_eq!((filed.ticket, filed.change), (first.clone(), Change::Full));
    }
    // A finding the ticket holds is still recognized.
    assert_eq!(file("fuzz", 49, &long).change, Change::Unchanged);
    // Three other families still get a ticket each, and a fourth joins one that has room.
    for family in ["drift", "oracle", "simulation"] {
        assert_eq!(file(family, 1, "failed").change, Change::Created);
    }
    let joined = file("replay", 1, "failed");
    assert_eq!(joined.change, Change::Commented);
    assert_ne!(joined.ticket, first);

    let comments = tickets::comments(&conn, &first).unwrap();
    assert_eq!(comments.len(), 49);
    assert!(comments.iter().all(|comment| comment.text.len() < 20_000));
    let dropped = hub::findings::dropped_finds(&conn, "fuzz", "").unwrap();
    assert_eq!(dropped.len(), 10);
    assert!(dropped[0].reason.contains(&first), "{}", dropped[0].reason);
}

#[test]
fn stale_commit_and_lagging_master_findings_are_filed_and_deduplicated() {
    use crate::upkeep::master_lag::MASTER_LAG_SECONDS;

    let now = start().now();
    let mut conn = hub::open_in_memory().unwrap();
    let current = "1111111111111111111111111111111111111111";
    let newer = "2222222222222222222222222222222222222222";
    conn.execute(
        "INSERT INTO promoted_commits(commit_sha, prefix_sha, promoted_at) VALUES (?1, ?1, ?2)",
        rusqlite::params![current, now.to_string()],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO promoted_commits(commit_sha, prefix_sha, promoted_at) VALUES (?1, ?1, ?2)",
        rusqlite::params![newer, now.plus_seconds(60.0).to_string()],
    )
    .unwrap();

    // A finding for a superseded promoted commit still creates an owned repair ticket with its
    // original commit, replay, output, and a requirement to reproduce on the current commit.
    let mut old_find = finding("fuzz", "1", "panic on old commit");
    old_find.commit = Commit::new(current).unwrap();
    let filed = find(&mut conn, UPKEEP, &old_find, now).unwrap();
    assert_eq!(filed.change, Change::Created);
    let created = ticket(&conn, &filed.ticket);
    assert!(created.body.contains(current));
    assert!(created.body.contains("replay: ignite test fuzz:1"));
    assert!(created.body.contains("panic on old commit"));
    assert!(created.body.contains(newer));
    assert!(
        created
            .body
            .contains("reproduce this check on the current commit")
    );
    assert!(
        created.acceptance.contains(
            "Reproduce each finding on the current commit before changing product behavior"
        )
    );
    assert_eq!(created.metadata["exploration"]["commit"], current);

    // Repeating the same finding after master advances deduplicates without adding a comment.
    let repeat = find(&mut conn, UPKEEP, &old_find, now.plus_seconds(30.0)).unwrap();
    assert_eq!(repeat.ticket, filed.ticket);
    assert_eq!(repeat.change, Change::Unchanged);
    assert_eq!(tickets::comments(&conn, &filed.ticket).unwrap().len(), 0);

    // A distinct finding for the newest promoted commit joins the unclaimed repair ticket.
    let mut fresh_find = finding("fuzz", "2", "panic on newer commit");
    fresh_find.commit = Commit::new(newer).unwrap();
    let joined = find(&mut conn, UPKEEP, &fresh_find, now.plus_seconds(120.0)).unwrap();
    assert_eq!(joined.ticket, filed.ticket);
    assert_eq!(joined.change, Change::Commented);

    // Once an unverified landing has waited MASTER_LAG_SECONDS without master moving, a finding
    // reported during lag still joins the unclaimed repair ticket with a lag note and deduplicates
    // on repeat.
    conn.execute(
        "INSERT INTO tickets(id, title, type, status, priority, created_at, updated_at,
                             created_by, landed_at, version)
         VALUES ('LAND1', 'Fix on staging', 'bug', 'closed', 2, ?1, ?1, 'w-1', ?1, 1)",
        [now.plus_seconds(120.0).to_string()],
    )
    .unwrap();
    let lagging_now = now.plus_seconds(120.0 + MASTER_LAG_SECONDS + 1.0);
    let mut lag_find = finding("fuzz", "3", "failure during lag");
    lag_find.commit = Commit::new(newer).unwrap();
    let during_lag = find(&mut conn, UPKEEP, &lag_find, lagging_now).unwrap();
    assert_eq!(during_lag.ticket, filed.ticket);
    assert_eq!(during_lag.change, Change::Commented);
    let lag_repeat = find(&mut conn, UPKEEP, &lag_find, lagging_now.plus_seconds(5.0)).unwrap();
    assert_eq!(lag_repeat.ticket, filed.ticket);
    assert_eq!(lag_repeat.change, Change::Unchanged);
    let comments = tickets::comments(&conn, &filed.ticket).unwrap();
    assert_eq!(comments.len(), 2);
    assert!(comments[1].text.contains(newer));
    assert!(comments[1].text.contains("replay: ignite test fuzz:3"));
    assert!(comments[1].text.contains("failure during lag"));
    assert!(comments[1].text.contains("lagging behind staging"));
}

#[test]
fn a_finding_far_behind_master_files_nothing_once_its_family_has_a_ticket() {
    use super::STALE_LANDINGS;

    let now = start().now();
    let mut conn = hub::open_in_memory().unwrap();
    let old = "1111111111111111111111111111111111111111";
    let promote = |conn: &rusqlite::Connection, sha: &str, prefix: &str, at: f64| {
        conn.execute(
            "INSERT INTO promoted_commits(commit_sha, prefix_sha, promoted_at) VALUES (?1, ?2, ?3)",
            rusqlite::params![sha, prefix, now.plus_seconds(at).to_string()],
        )
        .unwrap();
    };
    promote(&conn, old, old, 0.);
    let tip = format!("{STALE_LANDINGS:040x}");
    for n in 1..=STALE_LANDINGS {
        promote(&conn, &format!("{n:040x}"), &tip, 60.);
    }
    let mut stale = finding("client-corpus", "cards_1995", "orb jump");
    stale.commit = Commit::new(old).unwrap();

    // With no earlier ticket in the family, the finding still gets an owner.
    let first = find(&mut conn, UPKEEP, &stale, now).unwrap();
    assert_eq!(first.change, Change::Created);
    conn.execute(
        "UPDATE tickets SET status = 'closed' WHERE id = ?1",
        [&first.ticket],
    )
    .unwrap();

    // Once the family has a ticket, a finding that far behind master files nothing.
    let mut again = stale.clone();
    again.check = CheckName::new("client-corpus:cards_2001").unwrap();
    again.output = "row overlap".to_owned();
    let answered = find(&mut conn, UPKEEP, &again, now).unwrap();
    assert_eq!(answered.change, Change::Unchanged);
    assert_eq!(answered.ticket, first.ticket);
    assert_eq!(all_tickets(&conn, now).len(), 1);

    // A finding at the newest master files a ticket.
    let mut fresh = again.clone();
    fresh.commit = Commit::new(&tip).unwrap();
    let filed = find(&mut conn, UPKEEP, &fresh, now).unwrap();
    assert_eq!(filed.change, Change::Created);
    assert!(
        ticket(&conn, &filed.ticket)
            .acceptance
            .contains("check out the finding's commit")
    );
}

#[test]
fn nightly_dispatch_creates_one_bound_ticket_per_active_family_only_when_funded() {
    use ignite_core::explore::Audits;
    use ignite_core::fleet::{CloudPolicy, FleetSettings};
    use ignite_core::time::Timestamp;
    let mut db = hub::open_in_memory().unwrap();
    let now = Timestamp::parse("2026-12-13T05:00:00.000Z").unwrap();
    db.execute(
        "INSERT INTO promoted_commits(commit_sha,prefix_sha,promoted_at) VALUES (?1,?1,?2)",
        rusqlite::params!["a".repeat(40), now.to_string()],
    )
    .unwrap();
    let config = Audits {
        persistent_percent: 2.,
        differential_families: vec!["random".into()],
        ui_families: vec!["seeds".into()],
        ..Audits::default()
    };
    assert!(super::schedule(&mut db, now, -480).unwrap().is_empty());
    hub::audits::publish(&db, &config).unwrap();
    let fleet = FleetSettings {
        cloud: Some(CloudPolicy {
            enabled: true,
            max_sessions: 2,
            codex_sessions: 0,
        }),
        ..FleetSettings::default()
    };
    db.execute(
        "INSERT OR REPLACE INTO meta(key,value) VALUES ('fleet',?1)",
        [serde_json::to_string(&fleet).unwrap()],
    )
    .unwrap();
    let ids = super::schedule(&mut db, now, -480).unwrap();
    assert_eq!(ids.len(), 2);
    assert!(super::schedule(&mut db, now, -480).unwrap().is_empty());
    for id in ids {
        let row = ticket(&db, &id);
        assert!(row.labels.contains(&"machine:cloud".to_owned()));
        assert!(row.body.contains("ignite audit --nightly"));
        for instruction in [
            "after about 75 minutes and says to continue",
            "stops because the hub did not answer",
            "run the same command again while it fits in the time left in your two-hour cloud turn",
            "The allocation stays open until 6:00 AM Pacific.",
            "If the next invocation would exceed your turn and you have new results",
            "keep the audit instructions and update this same ticket's body with `ignite ticket update <ticket> --body-file <file>` before running `ignite release",
            "cumulative charged and executed CPU seconds, batches with a result, failures, and the count and wall time of assignments that started with saved checks",
            "Include the bounded timeout examples from the command summaries. Identify which invocations are already included in the totals.",
            "The next worker runs the command with the same ticket ID and adds only new results.",
            "On completion or expiry, close the ticket with the cumulative executed CPU, failures and any shortfall with its reason.",
        ] {
            assert!(
                row.body.contains(instruction),
                "missing instruction: {instruction}"
            );
        }
        assert!(row.body.contains(
            "In the closing note, add up the count and wall time of assignments that started with saved checks across all continuations."
        ));
        assert!(
            row.body
                .contains("bounded timeout examples from the command summaries")
        );
        assert!(row.parent.is_none());
        assert_eq!(row.status, Status::Open);
    }
}

#[test]
fn a_family_that_a_night_left_unverified_gets_one_open_ticket() {
    use ignite_core::explore::Audits;
    use ignite_core::fleet::{CloudPolicy, FleetSettings};
    use ignite_core::time::Timestamp;
    let mut db = hub::open_in_memory().unwrap();
    let now = Timestamp::parse("2026-12-13T05:00:00.000Z").unwrap();
    db.execute(
        "INSERT INTO promoted_commits(commit_sha,prefix_sha,promoted_at) VALUES (?1,?1,?2)",
        rusqlite::params!["a".repeat(40), now.to_string()],
    )
    .unwrap();
    let config = Audits {
        persistent_percent: 2.,
        differential_families: vec!["random".into()],
        ui_families: vec!["seeds".into()],
        ..Audits::default()
    };
    hub::audits::publish(&db, &config).unwrap();
    let fleet = FleetSettings {
        cloud: Some(CloudPolicy {
            enabled: true,
            max_sessions: 2,
            codex_sessions: 0,
        }),
        ..FleetSettings::default()
    };
    db.execute(
        "INSERT OR REPLACE INTO meta(key,value) VALUES ('fleet',?1)",
        [serde_json::to_string(&fleet).unwrap()],
    )
    .unwrap();
    let nightly = super::schedule(&mut db, now, -480).unwrap();
    assert!(super::shortfalls(&mut db, now).unwrap().is_empty());
    let after = now.plus_seconds(9. * 3600.);
    let filed = super::shortfalls(&mut db, after).unwrap();
    assert_eq!(filed.len(), 2);
    for id in &filed {
        let row = ticket(&db, id);
        assert_eq!(row.status, Status::Open);
        assert!(row.title.starts_with("Nightly "));
        assert!(nightly.iter().any(|n| row.body.contains(n.as_str())));
    }
    assert!(
        super::shortfalls(&mut db, after.plus_seconds(60.))
            .unwrap()
            .is_empty()
    );
}

#[test]
fn each_expired_night_gets_one_result_comment_and_only_a_short_one_gets_a_repair() {
    use ignite_core::explore::Audits;
    use ignite_core::fleet::{CloudPolicy, FleetSettings};
    use ignite_core::time::Timestamp;
    let mut db = hub::open_in_memory().unwrap();
    let now = Timestamp::parse("2026-12-13T05:00:00.000Z").unwrap();
    db.execute(
        "INSERT INTO promoted_commits(commit_sha,prefix_sha,promoted_at) VALUES (?1,?1,?2)",
        rusqlite::params!["a".repeat(40), now.to_string()],
    )
    .unwrap();
    let config = Audits {
        persistent_percent: 2.,
        differential_families: vec!["random".into()],
        ui_families: vec!["seeds".into()],
        ..Audits::default()
    };
    hub::audits::publish(&db, &config).unwrap();
    let fleet = FleetSettings {
        cloud: Some(CloudPolicy {
            enabled: true,
            max_sessions: 2,
            codex_sessions: 0,
        }),
        ..FleetSettings::default()
    };
    db.execute(
        "INSERT OR REPLACE INTO meta(key,value) VALUES ('fleet',?1)",
        [serde_json::to_string(&fleet).unwrap()],
    )
    .unwrap();
    let nightly = super::schedule(&mut db, now, -480).unwrap();
    assert_eq!(nightly.len(), 2);
    // The first family runs its whole allowance with one failure; the second has a run that
    // ended without a result.
    let limits: Vec<f64> = nightly
        .iter()
        .map(|id| {
            db.query_row(
                "SELECT limit_s FROM audit_nights WHERE ticket=?1",
                [id],
                |r| r.get(0),
            )
            .unwrap()
        })
        .collect();
    for (i, id) in nightly.iter().enumerate() {
        let (cpu, outcome) = if i == 0 {
            (limits[0], Some("fail"))
        } else {
            (400., None)
        };
        db.execute(
            "INSERT INTO audit_runs(machine,assigned_at,commit_sha,lane,family,ticket,finished_at,cpu_s,outcome)
             VALUES ('m','x','a',0,'f',?1,'y',?2,?3)",
            rusqlite::params![id, cpu, outcome],
        )
        .unwrap();
        db.execute(
            "UPDATE audit_nights SET spent_s=?1 WHERE ticket=?2",
            rusqlite::params![cpu, id],
        )
        .unwrap();
    }
    assert!(super::shortfalls(&mut db, now).unwrap().is_empty());
    assert_eq!(crate::upkeep::tests::comment_count(&db, &nightly[0]), 0);
    let after = now.plus_seconds(9. * 3600.);
    let repairs = super::shortfalls(&mut db, after).unwrap();
    assert_eq!(repairs.len(), 1);
    // A second pass changes nothing.
    assert!(
        super::shortfalls(&mut db, after.plus_seconds(60.))
            .unwrap()
            .is_empty()
    );
    let text = |id: &str| tickets::comments(&db, id).unwrap();
    let passing = text(&nightly[0]);
    assert_eq!(passing.len(), 1);
    assert!(passing[0].text.contains("failed results: 1"));
    assert!(passing[0].text.contains("verdict: exploration complete"));
    assert!(
        passing[0]
            .text
            .contains(&format!("pin: {}", "a".repeat(40)))
    );
    let short = text(&nightly[1]);
    assert_eq!(short.len(), 1);
    assert!(
        short[0]
            .text
            .contains("missing results: 1 runs, 400 CPU seconds")
    );
    assert!(short[0].text.contains("verdict: exploration shortfall"));
    let repair = ticket(&db, &repairs[0]);
    assert!(repair.body.contains(&nightly[1]));
    assert!(repair.body.contains("Nightly audit result for"));
}

#[test]
fn a_finding_from_a_fleet_mac_goes_wherever_its_family_can_run() {
    use std::path::PathBuf;

    use ignite_core::config::{Capabilities, Os};
    use ignite_core::manifest::Manifest;
    use ignite_core::protocol::hub::MachineRegister;
    use ignite_store::hub::fleet;

    use crate::routes::dispatch::{Routing, publish_check_families};
    use crate::upkeep::filing::Author;

    let now = start().now();
    let mut conn = hub::open_in_memory().unwrap();
    let mac = MachineRegister {
        machine: MachineId::new("m-1").unwrap(),
        name: "jarvis".to_owned(),
        os: Os::Macos,
        cores: 16,
        memory_mb: 65_536,
        families: Vec::new(),
        version: "v".to_owned(),
    };
    fleet::register(&conn, &mac, now).unwrap();
    let family = |name: &str, platforms: &str, resources: &str| {
        format!(
            "[family.{name}]\nkind = \"exploration\"\nadapter = \"jsonl\"\n\
             platforms = {platforms}\nresources = {resources}\nlist = \"list\"\n\
             run = \"run\"\nnext = \"next\"\ninputs = [\"src/**\"]\n"
        )
    };
    let manifest = [
        family("replayed", "\"any\"", "[\"oracle\"]"),
        family("native", "[\"macos\"]", "[]"),
        family("paired", "[\"linux\", \"macos\"]", "[\"vm\"]"),
    ]
    .join("\n");
    let manifest = Manifest::from_files(&[(PathBuf::from("checks.toml"), manifest)]).unwrap();
    publish_check_families(&conn, &manifest).unwrap();
    Routing {
        capabilities: Capabilities {
            names: [("oracle".to_owned(), "the built oracles".to_owned())].into(),
            ..Capabilities::default()
        },
        ..Routing::default()
    }
    .publish(&conn)
    .unwrap();

    let author = Author {
        actor: "daemon-m-1",
        machine: "m-1",
    };
    let mut filed = |name: &str| {
        let found = find(&mut conn, author, &finding(name, "1", "failed"), now).unwrap();
        assert_eq!(found.change, Change::Created);
        found.ticket
    };
    let replayed = filed("replayed");
    let native = filed("native");
    let paired = filed("paired");

    // No finding is pinned to the Mac that found it. The one that needs the oracles says so,
    // and only the family that runs on one system names it.
    let replayed = ticket(&conn, &replayed);
    assert_eq!(
        replayed.labels,
        ["found-by:replayed", "needs:oracle", "hub"]
    );
    assert_eq!(replayed.needs_os, None);
    let native = ticket(&conn, &native);
    assert_eq!(native.labels, ["found-by:native", "hub"]);
    assert_eq!(native.needs_os, Some(Os::Macos));
    let paired = ticket(&conn, &paired);
    assert_eq!(paired.labels, ["found-by:paired", "hub"]);
    assert_eq!(paired.needs_os, None);
}

/// Two seeds of one budget failure, as a family's runner prints them: the failing game's line,
/// then a progress line for each game in the batch.
fn budget_failure(turn: u32, decks: [&str; 2]) -> String {
    format!(
        "vellum: session: the game passed a budget of the engine \
         {{\"reason\":\"decisionsPerTurn\",\"session\":1,\"turn\":{turn}}}\n\
         seeds:10666271636985060/{}/0: pass in 4.1 s (1 of 2)\n\
         seeds:10666271636985061/{}/1: fail in 77.6 s (2 of 2)",
        decks[0], decks[1]
    )
}

#[test]
fn a_findings_signature_leaves_out_its_seed_numbers_and_batch() {
    use crate::upkeep::signature::Signature;

    let one = Signature::of_finding("seeds", &budget_failure(11, ["lands", "aluren"]), "jarvis");
    let two = Signature::of_finding("seeds", &budget_failure(7, ["hogaak", "aluren"]), "cygnus");
    assert_eq!(one.key(), two.key());
    let other = Signature::of_finding("seeds", "vellum: panic: a cost is unpayable", "jarvis");
    assert_ne!(one.key(), other.key());
    // An output that is nothing but lines naming checks keeps them, so it is not merged with
    // every other such output.
    let named = Signature::of_finding("seeds", "seeds:1/lands/0: fail", "jarvis");
    assert_ne!(named.diagnostic, "(no diagnostic output)");
}

#[test]
fn a_finding_at_a_commit_a_worker_holds_files_no_new_ticket() {
    let now = start().now();
    let mut conn = hub::open_in_memory().unwrap();
    let first = find(
        &mut conn,
        UPKEEP,
        &finding(
            "seeds",
            "1/aluren/0",
            &budget_failure(11, ["lands", "aluren"]),
        ),
        now,
    )
    .unwrap();
    assert_eq!(first.change, Change::Created);
    let claim = |conn: &mut rusqlite::Connection, status: &str| {
        conn.execute(
            "UPDATE tickets SET status = ?2, assignee = 'w-1', session = 'w-1' WHERE id = ?1",
            [&first.ticket, status],
        )
        .unwrap();
    };

    // Another seed of the same fault on the same commit, while a worker holds the ticket and
    // after it closed, adds nothing.
    for status in ["in_progress", "closed"] {
        claim(&mut conn, status);
        let again = finding(
            "seeds",
            "2/aluren/1",
            &budget_failure(7, ["hogaak", "aluren"]),
        );
        let filed = find(&mut conn, UPKEEP, &again, now).unwrap();
        assert_eq!(filed.ticket, first.ticket);
        assert_eq!(filed.change, Change::Unchanged);
        assert_eq!(all_tickets(&conn, now).len(), 1);
    }
    assert!(tickets::comments(&conn, &first.ticket).unwrap().is_empty());

    // A different fault on that commit adds nothing either: the worker replayed on a newer
    // commit, and a fault that survives there is found again by a batch at a newer commit.
    let other = find(
        &mut conn,
        UPKEEP,
        &finding("seeds", "3/lands/0", "vellum: panic: a cost is unpayable"),
        now,
    )
    .unwrap();
    assert_eq!(other.ticket, first.ticket);
    assert_eq!(other.change, Change::Unchanged);
    assert_eq!(all_tickets(&conn, now).len(), 1);

    // A finding on a newer commit is new, and a different fault there joins its ticket.
    let mut newer = finding(
        "seeds",
        "4/aluren/0",
        &budget_failure(9, ["lands", "aluren"]),
    );
    newer.commit = Commit::new("bcde").unwrap();
    let filed = find(&mut conn, UPKEEP, &newer, now).unwrap();
    assert_eq!(filed.change, Change::Created);
    assert_ne!(filed.ticket, first.ticket);
    let mut panic = finding("seeds", "5/lands/0", "vellum: panic: a cost is unpayable");
    panic.commit = Commit::new("bcde").unwrap();
    let joined = find(&mut conn, UPKEEP, &panic, now).unwrap();
    assert_eq!(joined.ticket, filed.ticket);
    assert_eq!(joined.change, Change::Commented);
}

/// A cloud batch's failure that a later landing fixed: the machine played it again at the newer
/// `master`, where it passed, so the hub files nothing and records the drop with its reason. One
/// that failed again there is filed, and its ticket says it still fails at the newer commit.
#[test]
fn a_finding_that_passes_at_the_newer_commit_files_nothing_and_is_recorded() {
    let now = start().now();
    let mut conn = hub::open_in_memory().unwrap();
    let family = "client-autoplay-explore";
    let rechecked = |scenario: &str, outcome| ExplorationFind {
        recheck: Some(Recheck {
            commit: Commit::new("beef").unwrap(),
            outcome,
        }),
        ..finding(family, scenario, "soft lock at decision 118")
    };

    let passes = rechecked("17/legacy-lands/0", Outcome::Pass);
    assert_eq!(report(&mut conn, UPKEEP, &passes, now).unwrap(), None);
    assert!(all_tickets(&conn, now).is_empty());
    let dropped = hub::findings::dropped_finds(&conn, family, "").unwrap();
    assert_eq!(dropped.len(), 1);
    assert_eq!(dropped[0].check_name, passes.check.as_str());
    assert_eq!(dropped[0].commit_sha, "abcd");
    assert_eq!(dropped[0].recheck_commit, "beef");
    assert_eq!(
        dropped[0].reason,
        "failed at abcd and passed when played again at beef"
    );

    let kept = rechecked("18/legacy-lands/1", Outcome::Fail);
    let filed = report(&mut conn, UPKEEP, &kept, now).unwrap().unwrap();
    assert_eq!(filed.change, Change::Created);
    assert!(
        ticket(&conn, &filed.ticket)
            .body
            .contains("It failed again when played at the newer commit beef.")
    );
    let unchecked = finding(family, "19/legacy-lands/0", "stall");
    let again = report(&mut conn, UPKEEP, &unchecked, now).unwrap().unwrap();
    assert_eq!(again.ticket, filed.ticket);
    assert_eq!(
        hub::findings::dropped_finds(&conn, family, "")
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn matrix_verdicts_distinguish_failure_shortfall_and_recovery_without_extra_filing() {
    let now = start().now();
    let mut db = hub::open_in_memory().unwrap();
    let commit = "a".repeat(40);
    let expires = now.plus_seconds(-3600.).to_string();
    let cases = [
        ("oracle-failed", vec![(7631., Some("fail"))]),
        ("oracle-empty", vec![]),
        ("oracle-passed", vec![(315., Some("pass"))]),
        (
            "oracle-recovered",
            vec![(400., Some("fail")), (315., Some("pass"))],
        ),
    ];
    let mut ids = BTreeMap::new();
    for (family, runs) in &cases {
        let id = apply(
            &mut db,
            vec![Operation::Create {
                fields: TicketFields {
                    title: Some(format!("Nightly {family}")),
                    ..TicketFields::default()
                },
                parent: None,
                deps: Vec::new(),
                request_key: None,
            }],
            now,
        )
        .remove(0);
        let spent: f64 = runs.iter().map(|r| r.0).sum();
        db.execute(
            "INSERT INTO audit_nights(night,family,commit_sha,expires,ticket,limit_s,spent_s,matrix)
             VALUES ('2026-12-20',?1,?2,?3,?4,7200.,?5,1)",
            rusqlite::params![family, commit, expires, id, spent],
        )
        .unwrap();
        for (cpu_s, outcome) in runs {
            db.execute(
                "INSERT INTO audit_runs(machine,assigned_at,commit_sha,lane,family,ticket,finished_at,cpu_s,outcome)
                 VALUES ('m','x',?1,0,?2,?3,'y',?4,?5)",
                rusqlite::params![commit, family, id, cpu_s, outcome],
            )
            .unwrap();
        }
        ids.insert(*family, id);
    }

    let repairs = super::shortfalls(&mut db, now).unwrap();
    assert_eq!(repairs.len(), 1);
    assert!(
        super::shortfalls(&mut db, now.plus_seconds(60.))
            .unwrap()
            .is_empty()
    );

    let comment = |family: &str| {
        let rows = tickets::comments(&db, &ids[family]).unwrap();
        assert_eq!(rows.len(), 1);
        rows[0].text.clone()
    };
    let failed = comment("oracle-failed");
    assert!(failed.contains("charged: 7631 CPU seconds"));
    assert!(failed.contains("with outcomes: 7631 CPU seconds in 1 batches"));
    assert!(failed.contains("failed results: 1"));
    assert!(failed.contains("missing results: 0 runs, 0 CPU seconds"));
    assert!(failed.contains("verdict: matrix failed: 1 failed result"));
    assert!(!failed.contains("verdict: matrix passed"));

    let empty = comment("oracle-empty");
    assert!(empty.contains("verdict: matrix shortfall: no run ended with a result"));

    let passed = comment("oracle-passed");
    assert!(passed.contains("failed results: 0"));
    assert!(
        passed.contains("verdict: matrix passed\n") || passed.ends_with("verdict: matrix passed")
    );

    let recovered = comment("oracle-recovered");
    assert!(recovered.contains("charged: 715 CPU seconds"));
    assert!(recovered.contains("with outcomes: 715 CPU seconds in 2 batches"));
    assert!(recovered.contains("failed results: 1"));
    assert!(recovered.contains("verdict: matrix passed after 1 failed result"));

    let repair = ticket(&db, &repairs[0]);
    assert!(repair.body.contains(&ids["oracle-empty"]));
    assert!(!repair.body.contains(&ids["oracle-failed"]));
    assert!(!repair.body.contains(&ids["oracle-passed"]));
    assert!(!repair.body.contains(&ids["oracle-recovered"]));
}
