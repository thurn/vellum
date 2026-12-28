use super::*;
use crate::dispatch::{SavedWork, TicketKind};

fn ready() -> ReadyTicket {
    ReadyTicket {
        id: "ticket".parse().unwrap(),
        kind: TicketKind::Ordinary,
        holds_tip: false,
        repairs_train: false,
        top_epic_p0: false,
        baseline_verification: false,
        nightly_audit: false,
        saved_work: SavedWork::None,
        epic: crate::shares::Group::General,
        allocation: 100,
        inherited_weight: None,
        ahead_since: None,
        chain: 0,
        created_at: Timestamp::EPOCH,
        labels: Vec::new(),
        expected_cores: 2.0,
        needs_build_slot: false,
        families: vec![crate::dispatch::RequiredFamily {
            name: "native".into(),
            platforms: crate::manifest::Platforms::Any(crate::manifest::AnyPlatform::Any),
        }],
        explicit_families: false,
        files: vec!["engine/src/main.rs".into(), "client/src/main.rs".into()],
        saved_files: Vec::new(),
        saving: None,
        pins: Pins::default(),
        needs_os: None,
        needs: Vec::new(),
        batch: false,
    }
}

fn ticket(ready: &ReadyTicket) -> PlacementTicket<'_> {
    PlacementTicket {
        ready,
        pins: &ready.pins,
    }
}

fn machine<'a>(name: &'a str, capacity: &'a CapacityReport) -> MachineView<'a> {
    MachineView {
        name,
        os: Os::Macos,
        families: &[],
        state: MachineState::Active,
        capacity,
        speed: Speed::ONE,
        provider: Some("codex"),
        busy: false,
        offers: None,
        batch_runs: 0,
    }
}

#[test]
fn cost_uses_donors_from_free_and_leased_trees_and_at_least_one_core() {
    let ready = ready();
    let ticket = ticket(&ready);
    let mut report = CapacityReport {
        free_cores: 5.0,
        worker_room: 1,
        queue_seconds: 10.0,
        outputs: ["engine/target", "client/target", "tools/target"]
            .map(str::to_owned)
            .into(),
        ..CapacityReport::default()
    };
    assert_eq!(
        cost(&ticket, &machine("one", &report)),
        Some(410.0 + TICKET_WORK_S)
    );
    report.free_trees.push(vec!["engine/target".into()]);
    report.free_cores = 0.5;
    assert_eq!(
        cost(&ticket, &machine("one", &report)),
        Some(1010.0 + TICKET_WORK_S)
    );
    report
        .leased_trees
        .insert("other".parse().unwrap(), vec!["client/target".into()]);
    assert_eq!(
        cost(&ticket, &machine("one", &report)),
        Some(10.0 + TICKET_WORK_S)
    );
}

#[test]
fn ineligible_machines_have_no_cost() {
    let mut ready = ready();
    ready.needs_os = Some(Os::Macos);
    ready.pins = Pins {
        machine: Some("one".into()),
        provider: Some("codex".into()),
        ..Pins::default()
    };
    let ticket = ticket(&ready);
    let room = CapacityReport {
        worker_room: 1,
        ..CapacityReport::default()
    };
    let no_room = CapacityReport::default();
    let wrong_families = ["web".to_owned()];
    for view in [
        MachineView {
            state: MachineState::ChecksOnly,
            ..machine("one", &room)
        },
        MachineView {
            os: Os::Windows,
            ..machine("one", &room)
        },
        MachineView {
            families: &wrong_families,
            ..machine("one", &room)
        },
        MachineView {
            provider: None,
            ..machine("one", &room)
        },
        MachineView {
            provider: Some("claude"),
            ..machine("one", &room)
        },
        machine("other", &room),
        machine("one", &no_room),
    ] {
        assert_eq!(cost(&ticket, &view), None);
    }
    assert_eq!(cost(&ticket, &machine("one", &room)), Some(TICKET_WORK_S));
}

#[test]
fn only_large_time_differences_or_exact_ties_defer_and_patience_expires() {
    let ready = ready();
    let ticket = ticket(&ready);
    let fast = CapacityReport {
        worker_room: 1,
        free_cores: 3.0,
        admit_cores: 4.0,
        ..CapacityReport::default()
    };
    let slower = CapacityReport {
        queue_seconds: 31.0,
        free_cores: 5.0,
        admit_cores: 10.0,
        ..fast.clone()
    };
    let almost = CapacityReport {
        queue_seconds: 30.0,
        ..slower.clone()
    };
    let tied = CapacityReport {
        queue_seconds: 0.0,
        ..slower.clone()
    };
    let first = Timestamp::EPOCH;
    let peer = || [machine("b", &fast)];
    assert_eq!(
        takes(
            &ticket,
            &machine("a", &slower),
            &peer(),
            Some(first),
            first.plus_seconds(59.999)
        ),
        Some("b")
    );
    assert_eq!(
        takes(
            &ticket,
            &machine("a", &slower),
            &peer(),
            Some(first),
            first.plus_seconds(60.0)
        ),
        None
    );
    assert_eq!(
        takes(&ticket, &machine("a", &almost), &peer(), None, first),
        None
    );
    assert_eq!(
        takes(&ticket, &machine("a", &tied), &peer(), None, first),
        Some("b")
    );
    assert_eq!(
        takes(&ticket, &machine("a", &fast), &peer(), None, first),
        None
    );
    assert_eq!(
        takes(&ticket, &machine("c", &fast), &peer(), None, first),
        Some("b")
    );
}

#[test]
fn a_slow_machine_leaves_a_ticket_to_a_faster_peer_with_room() {
    let ready = ready();
    let ticket = ticket(&ready);
    let report = CapacityReport {
        worker_room: 1,
        free_cores: 4.0,
        admit_cores: 4.0,
        outputs: vec!["engine/target".into()],
        ..CapacityReport::default()
    };
    let slow = |speed: f64| MachineView {
        speed: Speed::try_from(speed).unwrap(),
        ..machine("cygnus", &report)
    };
    // The ticket's work and its cold build both take longer on a slower machine.
    assert_eq!(
        cost(&ticket, &slow(0.5)),
        Some(2.0 * (250.0 + TICKET_WORK_S))
    );
    let fast = [machine("jarvis", &report)];
    assert_eq!(
        takes(&ticket, &slow(0.16), &fast, None, Timestamp::EPOCH),
        Some("jarvis")
    );
    // A busy fast machine still loses to an idle slow one once its wait outweighs the speed.
    let busy = CapacityReport {
        queue_seconds: 5_000.0,
        ..report.clone()
    };
    assert_eq!(
        takes(
            &ticket,
            &slow(0.16),
            &[machine("jarvis", &busy)],
            None,
            Timestamp::EPOCH
        ),
        None
    );
    // The faster machine never defers to the slower one.
    assert_eq!(
        takes(
            &ticket,
            &machine("jarvis", &report),
            &[slow(0.16)],
            None,
            Timestamp::EPOCH
        ),
        None
    );
}

#[test]
fn a_slow_machine_waits_for_a_busy_faster_peer_while_near_equal_peers_do_not() {
    let ready = ready();
    let ticket = ticket(&ready);
    let free = CapacityReport {
        worker_room: 1,
        free_cores: 4.0,
        admit_cores: 4.0,
        ..CapacityReport::default()
    };
    let busy_report = CapacityReport {
        worker_room: 0,
        ..free.clone()
    };
    let pressed_report = CapacityReport {
        memory_pressed: true,
        ..busy_report.clone()
    };
    let busy_jarvis = [MachineView {
        busy: true,
        ..machine("jarvis", &busy_report)
    }];
    let pressed_jarvis = [MachineView {
        busy: true,
        ..machine("jarvis", &pressed_report)
    }];
    let cygnus = MachineView {
        speed: Speed::try_from(0.13).unwrap(),
        ..machine("cygnus", &free)
    };
    let multivac = MachineView {
        speed: Speed::try_from(0.79).unwrap(),
        ..machine("multivac", &free)
    };
    let first = Timestamp::EPOCH;
    // Waiting for busy jarvis (1300 s) still beats starting on cygnus (5000 s).
    assert_eq!(
        takes(&ticket, &cygnus, &busy_jarvis, None, first),
        Some("jarvis")
    );
    assert_eq!(
        takes(
            &ticket,
            &cygnus,
            &busy_jarvis,
            Some(first),
            first.plus_seconds(BUSY_PATIENCE_S - 1.0)
        ),
        Some("jarvis")
    );
    // Once jarvis frees up after > 60 s, cygnus still defers rather than stealing it.
    let free_jarvis = [machine("jarvis", &free)];
    assert_eq!(
        takes(
            &ticket,
            &cygnus,
            &free_jarvis,
            Some(first),
            first.plus_seconds(300.0)
        ),
        Some("jarvis")
    );
    // Patience still expires after BUSY_PATIENCE_S so nothing starves forever.
    assert_eq!(
        takes(
            &ticket,
            &cygnus,
            &busy_jarvis,
            Some(first),
            first.plus_seconds(BUSY_PATIENCE_S)
        ),
        None
    );
    // Near-equal multivac (823 s) does not wait for busy jarvis (1300 s).
    assert_eq!(takes(&ticket, &multivac, &busy_jarvis, None, first), None);
    // A memory-pressed busy peer never defers the asker.
    assert_eq!(takes(&ticket, &cygnus, &pressed_jarvis, None, first), None);
}

/// Hands out `shards` batch tickets one at a time. Each round, the machines ask in the order
/// given and the first that does not defer takes the ticket, as the hub would see it when every
/// idle machine polls. Returns how many each machine took.
fn spread_shards(machines: &mut [MachineView<'_>], shards: usize) -> Vec<u32> {
    let mut ready = ready();
    ready.batch = true;
    let ticket = ticket(&ready);
    for _ in 0..shards {
        let taker = (0..machines.len())
            .find(|&i| {
                let peers: Vec<_> = machines
                    .iter()
                    .enumerate()
                    .filter(|&(j, _)| j != i)
                    .map(|(_, peer)| MachineView { ..*peer })
                    .collect();
                takes(&ticket, &machines[i], &peers, None, Timestamp::EPOCH).is_none()
            })
            .expect("some machine takes the shard");
        machines[taker].batch_runs += 1;
    }
    machines.iter().map(|machine| machine.batch_runs).collect()
}

#[test]
fn sibling_batch_tickets_spread_over_machines_with_free_cores() {
    let room = CapacityReport {
        worker_room: 3,
        free_cores: 8.0,
        admit_cores: 16.0,
        ..CapacityReport::default()
    };
    // The fastest machine asks first each time, and the slowest still gets a shard.
    let mut machines = [
        machine("jarvis", &room),
        MachineView {
            speed: Speed::try_from(0.79).unwrap(),
            ..machine("multivac", &room)
        },
        MachineView {
            speed: Speed::try_from(0.16).unwrap(),
            ..machine("cygnus", &room)
        },
    ];
    assert_eq!(spread_shards(&mut machines, 3), [1, 1, 1]);
}

#[test]
fn sibling_batch_tickets_stack_on_the_only_machine_with_room() {
    let room = CapacityReport {
        worker_room: 3,
        free_cores: 8.0,
        admit_cores: 16.0,
        ..CapacityReport::default()
    };
    let full = CapacityReport {
        worker_room: 0,
        ..room.clone()
    };
    let no_cores = CapacityReport {
        free_cores: 0.5,
        ..room.clone()
    };
    let mut machines = [
        machine("jarvis", &room),
        MachineView {
            busy: true,
            ..machine("multivac", &full)
        },
        machine("cygnus", &no_cores),
    ];
    assert_eq!(spread_shards(&mut machines, 3), [3, 0, 0]);
}

#[test]
fn a_batch_ticket_waits_for_a_free_peer_only_as_long_as_its_patience() {
    let room = CapacityReport {
        worker_room: 3,
        free_cores: 8.0,
        ..CapacityReport::default()
    };
    let mut batch = ready();
    batch.batch = true;
    let asker = MachineView {
        batch_runs: 1,
        ..machine("jarvis", &room)
    };
    let slow_peer = [MachineView {
        speed: Speed::try_from(0.16).unwrap(),
        ..machine("cygnus", &room)
    }];
    let first = Timestamp::EPOCH;
    let later = first.plus_seconds(BATCH_PATIENCE_S - 1.0);
    assert_eq!(
        takes(&ticket(&batch), &asker, &slow_peer, Some(first), later),
        Some("cygnus")
    );
    let expired = first.plus_seconds(BATCH_PATIENCE_S);
    assert_eq!(
        takes(&ticket(&batch), &asker, &slow_peer, Some(first), expired),
        None
    );
    // An ordinary ticket compares estimates only, whatever batch work the machines run.
    assert_eq!(
        takes(&ticket(&ready()), &asker, &slow_peer, None, first),
        None
    );
}
