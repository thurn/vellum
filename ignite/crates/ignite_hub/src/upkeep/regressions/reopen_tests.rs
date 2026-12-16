//! A tip round that sees a check fail again after its regression ticket closed reopens that
//! ticket as soon as it reports the failure, before any culprit search. The search's later
//! result only adds the culprit to the reopened ticket.

use std::collections::BTreeMap;

use serde_json::json;

use ignite_core::config::Os;
use ignite_core::ids::{CheckName, Commit, MachineId, TicketId};
use ignite_core::protocol::hub::{
    FoundBy, LandingRegression, MachineRegister, RegressionAttribution, RegressionReport,
};
use ignite_core::protocol::tickets::{
    CLI_LANDING_KEY, Operation, Status, TicketFields, TicketType, regression_culprit,
};
use ignite_core::tipround::CulpritSearch;
use ignite_core::traits::Clock;
use ignite_store::hub::{self, fleet, tickets, tips};

use super::{Outcome, file, landing};
use crate::upkeep::culprit_affinity;
use crate::upkeep::filing::UPKEEP;
use crate::upkeep::tests::{apply, create, start};

fn failed_at(tip: &str) -> RegressionReport {
    RegressionReport {
        check: "client:late-game".parse().unwrap(),
        first_bad: tip.parse().unwrap(),
        last_good: "0000".parse().unwrap(),
        caused_by: None,
        output: format!("failed at {tip}"),
        suspects: Vec::new(),
        platform: None,
        search: None,
        found_by: FoundBy::TipVerification,
        detected_at: Some(tip.parse().unwrap()),
    }
}

fn texts(conn: &rusqlite::Connection, id: &str) -> Vec<String> {
    tickets::comments(conn, id)
        .unwrap()
        .into_iter()
        .map(|comment| comment.text)
        .collect()
}

#[test]
fn a_failure_reported_before_its_search_reopens_the_closed_ticket() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let culprit = apply(
        &mut conn,
        vec![create("Seeded fixtures", TicketType::Task, None, &[])],
        clock.now(),
    )
    .remove(0);
    let (id, outcome) = file(&mut conn, UPKEEP, &failed_at("1111"), clock.now()).unwrap();
    assert_eq!(outcome, Outcome::Created);
    clock.advance(600.0);
    let close = Operation::Close {
        id: id.clone(),
        reason: "fixed".to_owned(),
        include_ready: false,
    };
    apply(&mut conn, vec![close], clock.now());

    // Two days later a held round sees the check fail again, and files it as soon as its
    // family finishes, leaving the search to the pool.
    clock.advance(2.0 * 86_400.0);
    let mut early = failed_at("2222");
    early.search = Some(CulpritSearch::NotRun {
        why: "master was held back".to_owned(),
    });
    let failure = LandingRegression {
        report: early,
        inputs: vec!["src/fixture.rs".to_owned()],
        input_hash: None,
    };
    let reopened = landing::file_handoff(&mut conn, UPKEEP, &failure, clock.now()).unwrap();

    assert_eq!(reopened, id);
    let ticket = tickets::load(&conn, &id).unwrap().unwrap();
    assert_eq!(ticket.status, Status::Open);
    assert_eq!(regression_culprit(&ticket), None);
    let comments = texts(&conn, &id);
    assert_eq!(comments.len(), 1, "{comments:?}");
    assert!(comments[0].contains("still fails"), "{comments:?}");

    // The search finds the culprit and only adds it.
    clock.advance(35.0 * 60.0);
    let pending = landing::next(&conn, UPKEEP.machine, clock.now())
        .unwrap()
        .expect("the reopen queued a culprit search");
    let mut report = pending.baseline.report.clone();
    report.search = Some(CulpritSearch::OneCandidate);
    report.caused_by = Some(TicketId::new(&culprit).unwrap());
    let result = RegressionAttribution {
        ticket: pending.ticket,
        report,
        assignment: pending.assignment,
    };
    landing::finish(&mut conn, UPKEEP, &result, clock.now()).unwrap();

    let ticket = tickets::load(&conn, &id).unwrap().unwrap();
    assert_eq!(ticket.status, Status::Open);
    assert_eq!(
        regression_culprit(&ticket).map(|culprit| culprit.to_string()),
        Some(culprit)
    );
    let comments = texts(&conn, &id);
    assert_eq!(comments.len(), 2, "{comments:?}");
    assert!(
        comments[1].starts_with("The culprit search for client:late-game finished."),
        "{comments:?}"
    );
}

fn register_machine(
    conn: &rusqlite::Connection,
    id: &str,
    name: &str,
    os: Os,
    now: ignite_core::time::Timestamp,
) {
    fleet::register(
        conn,
        &MachineRegister {
            machine: MachineId::new(id).unwrap(),
            name: name.to_owned(),
            os,
            cores: 8,
            memory_mb: 16_384,
            families: Vec::new(),
            version: "v".to_owned(),
        },
        now,
    )
    .unwrap();
}

fn culprit_landed_on(
    conn: &mut rusqlite::Connection,
    title: &str,
    machine: &str,
    now: ignite_core::time::Timestamp,
) -> TicketId {
    let id = apply(
        conn,
        vec![Operation::Create {
            fields: TicketFields {
                title: Some(title.to_owned()),
                ticket_type: Some(TicketType::Task),
                metadata: Some(BTreeMap::from([(
                    CLI_LANDING_KEY.to_owned(),
                    json!({ "machine": machine, "provider": "claude" }),
                )])),
                ..TicketFields::default()
            },
            parent: None,
            deps: Vec::new(),
            request_key: None,
        }],
        now,
    )
    .remove(0);
    TicketId::new(&id).unwrap()
}

fn report_for(
    check: &str,
    tip: &str,
    platform: Option<Os>,
    caused_by: Option<TicketId>,
) -> RegressionReport {
    let mut report = failed_at(tip);
    report.check = CheckName::new(check).unwrap();
    report.platform = platform;
    report.caused_by = caused_by;
    report
}

fn close_ticket(conn: &mut rusqlite::Connection, id: &str, at: ignite_core::time::Timestamp) {
    apply(
        conn,
        vec![Operation::Close {
            id: id.to_owned(),
            reason: "fixed".to_owned(),
            include_ready: false,
        }],
        at,
    );
}

#[test]
fn a_late_search_can_prefer_the_linux_worker_after_a_grouped_reopen() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    register_machine(&conn, "m-mac", "cygnus", Os::Macos, clock.now());
    register_machine(&conn, "m-linux", "multivac", Os::Linux, clock.now());
    let mac_culprit = culprit_landed_on(&mut conn, "macOS change", "m-mac", clock.now());
    let linux_culprit = culprit_landed_on(&mut conn, "Linux change", "m-linux", clock.now());

    // Initial macOS regression with macOS culprit affinity.
    let first = report_for(
        "test:one",
        "1111",
        Some(Os::Macos),
        Some(mac_culprit.clone()),
    );
    let (id, outcome) = file(&mut conn, UPKEEP, &first, clock.now()).unwrap();
    assert_eq!(outcome, Outcome::Created);
    let created = tickets::load(&conn, &id).unwrap().unwrap();
    assert_eq!(created.needs_os, Some(Os::Macos));
    assert_eq!(
        culprit_affinity::affinity(&created).map(|pin| pin.landing.machine.to_string()),
        Some("m-mac".to_owned())
    );

    // Group the lint failure with the test failure. Only the test gets fixed.
    let clippy = report_for("lint:desktop", "1111", Some(Os::Macos), None);
    assert_eq!(
        file(&mut conn, UPKEEP, &clippy, clock.now()).unwrap(),
        (id.clone(), Outcome::Added)
    );
    clock.advance(600.0);
    close_ticket(&mut conn, &id, clock.now());
    tips::regression_fixed(&conn, "test:one").unwrap();

    // The lint check fails on Linux before the search can name a culprit.
    clock.advance(600.0);
    let mut linux_fail = report_for("lint:desktop", "2222", Some(Os::Linux), None);
    linux_fail.search = Some(CulpritSearch::NotRun {
        why: "master was held back".to_owned(),
    });
    let handoff = LandingRegression {
        report: linux_fail,
        inputs: vec!["src/main.rs".to_owned()],
        input_hash: None,
    };
    assert_eq!(
        landing::file_handoff(&mut conn, UPKEEP, &handoff, clock.now()).unwrap(),
        id
    );
    let reopened = tickets::load(&conn, &id).unwrap().unwrap();
    assert_eq!(reopened.needs_os, Some(Os::Linux));
    assert_eq!(culprit_affinity::affinity(&reopened), None);

    // A fixed check must not keep its transcript or block the new culprit search.
    assert_eq!(regression_culprit(&reopened), None);
    clock.advance(60.0);
    let pending = landing::next(&conn, UPKEEP.machine, clock.now())
        .unwrap()
        .expect("reopen queued a culprit search");
    let mut attr_report = pending.baseline.report.clone();
    attr_report.search = Some(CulpritSearch::OneCandidate);
    attr_report.caused_by = Some(linux_culprit.clone());
    landing::finish(
        &mut conn,
        UPKEEP,
        &RegressionAttribution {
            ticket: pending.ticket,
            report: attr_report,
            assignment: pending.assignment,
        },
        clock.now(),
    )
    .unwrap();
    let attributed = tickets::load(&conn, &id).unwrap().unwrap();
    assert_eq!(regression_culprit(&attributed), Some(linux_culprit));
    assert_eq!(
        culprit_affinity::affinity(&attributed)
            .unwrap()
            .landing
            .machine
            .as_str(),
        "m-linux"
    );

    // A confirmed culprit on macOS cannot make that machine eligible for the Linux fix.
    clock.advance(60.0);
    close_ticket(&mut conn, &id, clock.now());
    clock.advance(60.0);
    let direct = report_for("lint:desktop", "4444", Some(Os::Linux), Some(mac_culprit));
    assert_eq!(
        file(&mut conn, UPKEEP, &direct, clock.now()).unwrap(),
        (id.clone(), Outcome::Reopened)
    );
    let reopened = tickets::load(&conn, &id).unwrap().unwrap();
    assert_eq!(reopened.needs_os, Some(Os::Linux));
    assert_eq!(culprit_affinity::affinity(&reopened), None);
}

#[test]
fn reopen_by_portable_check_clears_macos_requirement_without_hard_pinning() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    register_machine(&conn, "m-mac", "cygnus", Os::Macos, clock.now());
    let mac_culprit = culprit_landed_on(&mut conn, "macOS change", "m-mac", clock.now());

    let mut mac = failed_at("1111");
    mac.check = CheckName::new("test:one").unwrap();
    mac.platform = Some(Os::Macos);
    let (id, _) = file(&mut conn, UPKEEP, &mac, clock.now()).unwrap();
    assert_eq!(
        tickets::load(&conn, &id).unwrap().unwrap().needs_os,
        Some(Os::Macos)
    );

    let mut portable = failed_at("1111");
    portable.check = CheckName::new("source:file-length").unwrap();
    portable.platform = None;
    let (same, outcome) = file(&mut conn, UPKEEP, &portable, clock.now()).unwrap();
    assert_eq!((same.as_str(), outcome), (id.as_str(), Outcome::Added));
    clock.advance(600.0);
    close_ticket(&mut conn, &id, clock.now());
    tips::regression_fixed(&conn, "test:one").unwrap();

    // Reopen with only the portable check failing.
    clock.advance(600.0);
    portable.first_bad = Commit::new("2222").unwrap();
    portable.detected_at = Some(Commit::new("2222").unwrap());
    portable.caused_by = Some(mac_culprit);
    let (reopened_id, outcome) = file(&mut conn, UPKEEP, &portable, clock.now()).unwrap();
    assert_eq!(
        (reopened_id.as_str(), outcome),
        (id.as_str(), Outcome::Reopened)
    );
    let reopened = tickets::load(&conn, &id).unwrap().unwrap();
    assert_eq!(reopened.needs_os, None);
    assert!(
        !reopened
            .labels
            .iter()
            .any(|label| label.starts_with("machine:"))
    );
    assert_eq!(
        culprit_affinity::affinity(&reopened).map(|pin| pin.landing.machine.to_string()),
        Some("m-mac".to_owned()),
        "portable fix can still prefer the culprit's machine without hard-pinning OS"
    );
}

pub(super) fn publish_families(conn: &rusqlite::Connection) {
    use crate::routes::dispatch::publish_check_families;
    use ignite_core::manifest::Manifest;

    let declarations = r#"
[family.lint]
kind = "regression"
adapter = "jsonl"
platforms = ["macos", "linux"]
defer_platforms = ["linux"]
list = "list"
run = "run"
inputs = ["src/**"]

[family.sdk]
kind = "regression"
adapter = "jsonl"
platforms = ["macos"]
list = "list"
run = "run"
inputs = ["phone/**"]
"#;
    let manifest =
        Manifest::from_files(&[("checks.toml".into(), declarations.to_owned())]).unwrap();
    publish_check_families(conn, &manifest).unwrap();
}

#[test]
fn either_supported_worker_can_claim_a_repair_but_the_sdk_needs_a_mac() {
    use crate::routes::dispatch::tests::{free, post, share_providers};

    for (check, os, eligible) in [
        ("lint:desktop", Os::Macos, true),
        ("lint:desktop", Os::Linux, true),
        ("lint:desktop", Os::Windows, false),
        ("sdk:phone", Os::Macos, true),
        ("sdk:phone", Os::Linux, false),
    ] {
        let clock = start();
        let mut conn = hub::open_in_memory().unwrap();
        share_providers(&mut conn, &["claude"]);
        register_machine(&conn, "m-1", "worker", os, clock.now());
        publish_families(&conn);
        let report = report_for(check, "1111", Some(Os::Macos), None);
        let (id, _) = file(&mut conn, UPKEEP, &report, clock.now()).unwrap();
        let mut request = free("m-1", &["local_a"]);
        request["os"] = json!(os);
        request["explain"] = json!(true);
        let (status, reply) = post(&mut conn, "/next", &request, clock.now());
        assert_eq!(status, 200, "{reply}");
        assert_eq!(
            reply["ticket"] == id,
            eligible,
            "{check} on {os:?}: {reply}"
        );
    }
}

#[test]
fn an_existing_repair_loses_its_automatic_pin_and_keeps_its_legacy_proof() {
    let clock = start();
    let mut conn = hub::open_in_memory().unwrap();
    let report = report_for("lint:desktop", "1111", Some(Os::Macos), None);
    let (id, _) = file(&mut conn, UPKEEP, &report, clock.now()).unwrap();
    assert_eq!(
        tickets::load(&conn, &id).unwrap().unwrap().needs_os,
        Some(Os::Macos)
    );
    conn.execute("UPDATE regressions SET platform = NULL", [])
        .unwrap();
    publish_families(&conn);
    super::settle(&mut conn, clock.now()).unwrap();
    assert_eq!(tickets::load(&conn, &id).unwrap().unwrap().needs_os, None);
    let platform: String = conn
        .query_row("SELECT platform FROM regressions", [], |r| r.get(0))
        .unwrap();
    assert_eq!(platform, "macos");
}
