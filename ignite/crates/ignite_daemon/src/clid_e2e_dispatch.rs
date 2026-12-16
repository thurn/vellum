//! Concurrent provider dispatch and landing.

use super::*;

#[test]
fn cli_e2e_four_workers_on_two_providers_start_with_room_and_leave_at_landing() {
    use ignite_core::config::Os;
    use ignite_core::protocol::hub::Landed;
    use ignite_core::protocol::tickets::LandedWork;
    use ignite_core::traits::Hub;

    use crate::dispatchd::{HeadlessDispatch, Setup};

    let rig = Rig::new("worker-room");
    let fake_turn = [Init, Wait, Done, codex_init("fake-room"), codex_done()];
    probe_dispatch_providers(&rig);

    let headless_dispatch = HeadlessDispatch::new(
        Pool::new(Rig::open(&rig.home)),
        rig.host.clone(),
        Setup {
            os: Os::Macos,
            families: Vec::new(),
        },
    );
    headless_dispatch.set_cli(rig.daemon.clone(), &rig.ctx.config);
    for n in 1..=4 {
        queue_room_ticket(&rig, n);
        rig.script(n + 2, &fake_turn);
    }

    assert!(headless_dispatch.view().unwrap().is_empty());
    headless_dispatch.tick(&rig.ctx);
    let first_batch = headless_dispatch.view().unwrap();
    assert_eq!(first_batch.len(), 3);
    for worker in first_batch {
        lock(&rig.host.holders).insert(worker.session, worker.ticket.unwrap());
    }
    headless_dispatch.tick(&rig.ctx);
    for n in 3..=6 {
        rig.wait_started(n);
    }
    let workers = headless_dispatch.view().unwrap();
    assert_eq!(workers.len(), 4);
    for (app, tickets) in [("claude", ["T.1", "T.3"]), ("fake", ["T.2", "T.4"])] {
        let slots = rig.daemon.slots(app);
        assert_eq!(
            slots.iter().map(|slot| slot.index).collect::<Vec<_>>(),
            [1, 2]
        );
        assert_eq!(
            slots
                .iter()
                .map(|slot| slot.ticket.as_ref().unwrap().as_str())
                .collect::<Vec<_>>(),
            tickets,
        );
    }
    for worker in &workers {
        lock(&rig.host.holders).insert(worker.session.clone(), worker.ticket.clone().unwrap());
    }
    headless_dispatch.tick(&rig.ctx);
    assert!(
        headless_dispatch
            .view()
            .unwrap()
            .iter()
            .all(|worker| worker.state == "working")
    );

    for worker in &workers {
        rig.hub
            .landed(&Landed {
                ticket: worker.ticket.clone().unwrap(),
                machine: rig.ctx.machine.clone(),
                session: worker.session.clone(),
                work: LandedWork {
                    commits: vec!["abc1234".parse().unwrap()],
                    files: Vec::new(),
                    note: "Landed the test ticket.".to_owned(),
                    ..LandedWork::default()
                },
                fresh: false,
                pressure: None,
                defer_successor: false,
                test_only_files: Vec::new(),
                harness_files: Vec::new(),
                switch_on: Vec::new(),
                retire: Vec::new(),
                still_failing: Vec::new(),
                gate_failures: Vec::new(),
                cloud_gate: None,
                release: None,
                restores_revert: None,
            })
            .unwrap();
        lock(&rig.host.holders).remove(&worker.session);
    }
    for n in 3..=6 {
        rig.open_gate(n);
    }
    for worker in &workers {
        rig.wait_turn(&worker.session, 1);
    }
    rig.daemon.step().unwrap();
    headless_dispatch.tick(&rig.ctx);
    assert!(headless_dispatch.view().unwrap().is_empty());
    assert!(store::list(&Rig::open(&rig.home)).unwrap().is_empty());
}

fn probe_dispatch_providers(rig: &Rig) {
    rig.script(1, &[Init, Say("ready".to_owned()), Done]);
    rig.script(
        2,
        &[
            codex_init("fake-probe"),
            codex_message("ready"),
            codex_done(),
        ],
    );
    let fake = &rig.daemon.app("fake").unwrap().app;
    rig.health
        .tick(&rig.ctx, &[("claude", &Claude), ("fake", fake.as_ref())]);
    assert!(rig.daemon.offers("claude"));
    assert!(rig.daemon.offers("fake"));
}

fn queue_room_ticket(rig: &Rig, n: u32) {
    let provider = if n.is_multiple_of(2) {
        "fake"
    } else {
        "claude"
    };
    let ticket = TicketId::new(format!("T.{n}")).unwrap();
    let key = SessionId::new(format!("reservation-{n}")).unwrap();
    let detail = serde_json::from_value(serde_json::json!({
        "id": ticket, "next_child": 1, "title": "Test ticket", "type": "bug",
        "status": "open", "priority": 2, "created_at": rig.clock.now(),
        "created_by": "test", "updated_at": rig.clock.now(), "version": 1,
        "edges": [], "children": [], "ready": true, "blocked_by": [],
    }))
    .unwrap();
    rig.hub.insert_ticket(detail);
    rig.hub.queue_reservation(Reservation {
        master_blocker: false,
        provider: Some(provider.to_owned()),
        ticket,
        machine: rig.ctx.machine.clone(),
        session: key,
        expires_at: rig.clock.now().plus_seconds(600.0),
        code: format!("code-{n}"),
    });
}
