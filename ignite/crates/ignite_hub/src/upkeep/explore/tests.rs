use std::collections::BTreeMap;

use ignite_core::ids::{CheckName, Commit, MachineId};
use ignite_core::protocol::tickets::{Operation, Status, TicketFields};
use ignite_core::traits::Clock;
use ignite_store::hub::{self, tickets};

use super::{ExplorationFind, find};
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
fn approving_an_exploration_ticket_keeps_its_findings_fixed() {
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

    let later = find(
        &mut conn,
        UPKEEP,
        &finding("fuzz", "17", "wrong result"),
        now,
    )
    .unwrap();
    assert_eq!(later.change, Change::Created);
    assert_ne!(later.ticket, first.ticket);
    assert_eq!(ticket(&conn, &later.ticket).status, Status::PendingApproval);
    assert!(tickets::comments(&conn, &first.ticket).unwrap().is_empty());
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
    hub::audits::publish(&db, &config).unwrap();
    assert!(super::schedule(&mut db, now, -480).unwrap().is_empty());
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
        assert!(row.parent.is_none());
        assert_eq!(row.status, Status::Open);
    }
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
