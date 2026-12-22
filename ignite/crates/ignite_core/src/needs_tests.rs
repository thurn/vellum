use std::collections::BTreeMap;

use super::*;
use crate::fakes::FakeHub;
use crate::protocol::tickets::TicketDetail;
use crate::traits::Hub;

fn capabilities() -> Capabilities {
    let names =
        ["fleet", "gpu", "person"].map(|name| (name.to_owned(), format!("the {name} capability")));
    Capabilities {
        names: BTreeMap::from(names),
        paths: BTreeMap::from([
            ("tools/cloud/**".to_owned(), "fleet".to_owned()),
            ("ignite/**".to_owned(), "fleet".to_owned()),
        ]),
        release_source: None,
    }
}

fn ticket(id: &str, labels: &[&str]) -> TicketDetail {
    let parent = id.rsplit_once('.').map(|(parent, _)| parent);
    serde_json::from_value(serde_json::json!({
        "id": id, "parent": parent, "next_child": 1, "title": "A ticket",
        "type": "task", "status": "open", "priority": 2, "assignee": null,
        "labels": labels, "defer_until": null, "close_reason": null,
        "created_at": "2027-01-01T00:00:00.000Z", "created_by": "test",
        "updated_at": "2027-01-01T00:00:00.000Z", "closed_at": null, "version": 1,
        "edges": [], "children": [], "ready": true, "blocked_by": [],
    }))
    .unwrap()
}

fn needs_of(hub: &FakeHub, id: &str, files: &[&str]) -> Vec<Need> {
    let files: Vec<String> = files.iter().map(|&f| f.to_owned()).collect();
    let lookup = |id: &TicketId| {
        hub.ticket(id)
            .ok()
            .map(|detail| (detail.ticket.parent, detail.ticket.labels))
    };
    effective_needs(&id.parse().unwrap(), lookup, &files, "", &capabilities())
}

fn need(capability: &str, source: NeedSource) -> Need {
    Need {
        capability: Capability::new(capability),
        source,
    }
}

#[test]
fn own_labels_come_first_then_the_nearest_ancestor_then_paths() {
    let hub = FakeHub::default();
    hub.insert_ticket(ticket("E", &["needs:fleet", "needs:gpu"]));
    hub.insert_ticket(ticket("E.1", &["needs:gpu", "tier:light"]));
    hub.insert_ticket(ticket("E.1.2", &["needs:person"]));
    let id = |s: &str| s.parse::<TicketId>().unwrap();
    assert_eq!(
        needs_of(&hub, "E.1.2", &["ignite/src/lib.rs"]),
        [
            need("person", NeedSource::Label),
            need("gpu", NeedSource::Inherited { ticket: id("E.1") }),
            need("fleet", NeedSource::Inherited { ticket: id("E") }),
        ]
    );
    assert_eq!(
        needs_of(&hub, "E.1", &["tools/cloud/setup.sh"]),
        [
            need("gpu", NeedSource::Label),
            need("fleet", NeedSource::Inherited { ticket: id("E") }),
        ]
    );
}

#[test]
fn paths_add_needs_and_undeclared_labels_add_none() {
    let hub = FakeHub::default();
    // `needs:macos` is not a declared capability, so it is no capability need.
    hub.insert_ticket(ticket("T", &["needs:macos", "needs:"]));
    assert_eq!(
        needs_of(&hub, "T", &["engine/src/lib.rs", "tools/cloud/setup.sh"]),
        [need(
            "fleet",
            NeedSource::Path {
                pattern: "tools/cloud/**".to_owned(),
                file: "tools/cloud/setup.sh".to_owned(),
            }
        )]
    );
    assert!(needs_of(&hub, "T", &["engine/src/lib.rs"]).is_empty());
    // A ticket the lookup does not know still gets its path needs.
    assert_eq!(needs_of(&hub, "U", &["ignite/Cargo.toml"]).len(), 1);
}

#[test]
fn needs_serialize_with_their_source() {
    let need = need(
        "fleet",
        NeedSource::Inherited {
            ticket: "E".parse().unwrap(),
        },
    );
    let json = serde_json::to_value(&need).unwrap();
    assert_eq!(
        json,
        serde_json::json!({"capability": "fleet", "source": {"kind": "inherited", "ticket": "E"}})
    );
    assert_eq!(serde_json::from_value::<Need>(json).unwrap(), need);
    assert_eq!(Capability::new("gpu").label(), "needs:gpu");
}

/// The needs that changing only `file` gives a ticket with no labels under `capabilities`.
fn needs_for_file(capabilities: &Capabilities, file: &str) -> Vec<Need> {
    let id: TicketId = "T".parse().unwrap();
    effective_needs(&id, |_| None, &[file.to_owned()], "", capabilities)
}

/// `release-source` makes a change to the released executable's source need its capability,
/// and leaves out the check manifests and a crate the release build never compiles, by the
/// same function that decides whether a landing moves the release ref.
#[test]
fn only_released_source_needs_the_release_source_capability() {
    let capabilities = Capabilities {
        release_source: Some("fleet".to_owned()),
        paths: BTreeMap::new(),
        ..capabilities()
    };
    assert_eq!(
        needs_for_file(&capabilities, "ignite/crates/ignite_daemon/src/lib.rs"),
        [need(
            "fleet",
            NeedSource::Path {
                pattern: "release-source".to_owned(),
                file: "ignite/crates/ignite_daemon/src/lib.rs".to_owned(),
            }
        )]
    );
    for file in [
        "ignite/checks/client.toml",
        "ignite/crates/ignite_sim/src/sim.rs",
    ] {
        assert_eq!(needs_for_file(&capabilities, file), [], "{file}");
    }
}

/// The repository's own `ignite.toml`: a ticket that names Ignite's source, released or not,
/// a check manifest or `docs/ignite.md` may go to the cloud, whose landings of the released
/// source the hub queues for a fleet machine to publish. One that changes `ignite.toml` or the
/// cloud setup script still needs `fleet`.
#[test]
fn the_repository_lets_the_cloud_change_ignite_source() {
    let text = crate::test_files::read_to_string("ignite.toml").unwrap();
    let config = crate::config::Config::parse("ignite.toml", &text).unwrap();
    let capabilities = &config.capabilities;
    let fleet = |file: &str| {
        needs_for_file(capabilities, file)
            .iter()
            .any(|need| need.capability.as_str() == "fleet")
    };
    for file in [
        "ignite/checks/client.toml",
        "ignite/crates/ignite_sim/src/sim.rs",
        "docs/ignite.md",
        "ignite/crates/ignite_daemon/src/lib.rs",
        "ignite/crates/ignite_daemon/src/sched/mod.rs",
        "ignite/Cargo.lock",
    ] {
        assert!(!fleet(file), "{file}");
    }
    for file in ["ignite.toml", "tools/cloud/setup.sh"] {
        assert!(fleet(file), "{file}");
    }
}

/// A ticket whose text names a command only a fleet machine can run needs `fleet`, as a cloud
/// session's release with `--needs fleet` would have recorded; one that names none needs
/// nothing, and the need is left out when no `fleet` capability is declared.
#[test]
fn a_ticket_naming_a_hub_command_needs_fleet() {
    let id: TicketId = "T1".parse().unwrap();
    let text = "Read `ignite ledger --hours 24`, then close the stale ones.";
    assert_eq!(
        effective_needs(&id, |_| None, &[], text, &capabilities()),
        [need(
            "fleet",
            NeedSource::Command {
                command: "ignite ledger".to_owned()
            }
        )]
    );
    let cloud_only = "Run `ignite check`, then `ignite close -m done`.";
    assert_eq!(
        effective_needs(&id, |_| None, &[], cloud_only, &capabilities()),
        []
    );
    let mut without_fleet = capabilities();
    without_fleet.names.remove("fleet");
    assert_eq!(
        effective_needs(&id, |_| None, &[], text, &without_fleet),
        []
    );
}

/// A maintenance round reaches what its playbook reviews through the cloud listener, so its
/// label alone needs nothing. A `needs:fleet` label, inherited or its own, or a hub command its
/// text names still keeps it on the fleet.
#[test]
fn a_maintenance_round_needs_the_fleet_only_from_an_explicit_source() {
    let hub = FakeHub::default();
    hub.insert_ticket(ticket("M", &["maintenance"]));
    hub.insert_ticket(ticket("M.1", &["maintenance", "tier:high"]));
    hub.insert_ticket(ticket("M.2", &["maintenance", "needs:fleet"]));
    hub.insert_ticket(ticket("F", &["needs:fleet"]));
    hub.insert_ticket(ticket("F.1", &["maintenance"]));
    assert_eq!(needs_of(&hub, "M.1", &[]), []);
    assert_eq!(
        needs_of(&hub, "M.2", &[]),
        [need("fleet", NeedSource::Label)]
    );
    assert_eq!(
        needs_of(&hub, "F.1", &[]),
        [need(
            "fleet",
            NeedSource::Inherited {
                ticket: "F".parse().unwrap()
            }
        )]
    );
    let text = "Run `ignite ticket list --label bug-report --all --json`.";
    let lookup = |id: &TicketId| {
        hub.ticket(id)
            .ok()
            .map(|detail| (detail.ticket.parent, detail.ticket.labels))
    };
    assert_eq!(
        effective_needs(&"M.1".parse().unwrap(), lookup, &[], text, &capabilities()),
        [need(
            "fleet",
            NeedSource::Command {
                command: "ignite ticket list".to_owned()
            }
        )]
    );
}

/// A ticket labeled `coordinator` files its shards, waits on them and clears its reserve in one
/// `ignite ticket batch`, which the cloud listener serves, so naming that command needs nothing.
/// Its scoped reads work too. The label counts only on the ticket
/// itself: an epic labeled `coordinator` does not make its children coordinators.
#[test]
fn a_coordinator_may_name_its_batch_descendant_lists_and_parent_plan() {
    let hub = FakeHub::default();
    hub.insert_ticket(ticket("E", &["coordinator"]));
    hub.insert_ticket(ticket("E.1", &["coordinator", "tier:light"]));
    hub.insert_ticket(ticket("E.2", &["tier:light"]));
    let lookup = |id: &TicketId| {
        hub.ticket(id)
            .ok()
            .map(|detail| (detail.ticket.parent, detail.ticket.labels))
    };
    let needs = |id: &str, text: &str| {
        effective_needs(&id.parse().unwrap(), lookup, &[], text, &capabilities())
    };
    let named = |command: &str| {
        [need(
            "fleet",
            NeedSource::Command {
                command: command.to_owned(),
            },
        )]
    };
    let batch = "Use one `ignite ticket batch` to file the three shards and wait on them.";
    assert_eq!(needs("E.1", batch), []);
    assert_eq!(needs("E.2", batch), named("ignite ticket batch"));
    // Every cloud session may name --ancestor lists and plain dep add; plan check stays for
    // coordinators only.
    for command in [
        "ticket list --ancestor E",
        "list --ancestor=F --json",
        "ticket dep add E.1 E.2",
    ] {
        let text = format!("Run `ignite {command}`.");
        assert_eq!(needs("E.1", &text), [], "{text}");
        assert_eq!(needs("E.2", &text), [], "{text}");
    }
    let plan = "Run `ignite plan check E`.";
    assert_eq!(needs("E.1", plan), []);
    assert_eq!(needs("E.2", plan), named("ignite plan check"));
    for command in [
        "ticket list",
        "list --all",
        "ticket list --ancestor E --all",
        "ticket dep remove E.1 E.2",
        "ticket dep add E.1 E.2 --external",
        "plan check F",
        "fleet",
    ] {
        let text = format!("Run `ignite {command}`.");
        assert!(!needs("E.1", &text).is_empty(), "{text}");
        assert!(!needs("E.2", &text).is_empty(), "{text}");
    }
    let close = "Then `ignite ticket close` the stale shards in one `ignite ticket batch`.";
    assert_eq!(needs("E.1", close), named("ignite ticket close"));
    let update = "Use `ignite ticket batch`, then `ignite ticket update E.2 --notes x`.";
    assert_eq!(needs("E.1", update), named("ignite ticket update"));
}

/// A ticket labeled `attach-own` may name `ignite ticket attach` without needing the fleet,
/// while keeping every coordinator-only command on the fleet. Like `coordinator`, the label
/// counts only on the ticket itself and is never inherited from an epic.
#[test]
fn attach_own_may_name_ticket_attach_without_coordinator_rights() {
    let hub = FakeHub::default();
    hub.insert_ticket(ticket("E", &["attach-own"]));
    hub.insert_ticket(ticket("E.1", &["attach-own", "tier:light"]));
    hub.insert_ticket(ticket("E.2", &["tier:light"]));
    hub.insert_ticket(ticket("E.3", &["coordinator", "tier:light"]));
    let lookup = |id: &TicketId| {
        hub.ticket(id)
            .ok()
            .map(|detail| (detail.ticket.parent, detail.ticket.labels))
    };
    let needs = |id: &str, text: &str| {
        effective_needs(&id.parse().unwrap(), lookup, &[], text, &capabilities())
    };
    let named = |command: &str| {
        [need(
            "fleet",
            NeedSource::Command {
                command: command.to_owned(),
            },
        )]
    };
    let attach = "Attach with `ignite ticket attach E.1 report.tar.gz --no-comment`.";
    assert_eq!(needs("E.1", attach), []);
    assert_eq!(needs("E.3", attach), []);
    assert_eq!(needs("E.2", attach), named("ignite ticket attach"));
    assert_eq!(
        needs("E.1", "Run `ignite ticket batch`."),
        named("ignite ticket batch")
    );
    assert_eq!(
        needs("E.1", "Run `ignite plan check E`."),
        named("ignite plan check")
    );
}
