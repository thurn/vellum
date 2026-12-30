//! What a restart of the daemon does with a launch it cut off, over the launcher rig of
//! `cloud_launch_tests.rs`.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use ignite_core::protocol::hub::Reservation;

use super::tests::{Rig, TICKET};
use super::*;

/// The reservation the rig's hub would give, taken off its queue as the launcher takes it.
fn reserved(rig: &Rig) -> Reservation {
    rig.reserve();
    let next = lock(&rig.hub.next).remove(0);
    let NextReply::Reserved(reservation) = next else {
        panic!("{next:?}");
    };
    reservation
}

#[test]
fn cloud_launch_e2e_a_restart_before_the_launch_turn_gives_the_ticket_back() {
    let rig = Rig::new("reservation-unlaunched");
    rig.store_routine();
    let reservation = reserved(&rig);
    rig.launcher
        .hold_reservation(&reservation, &LaunchTimes::new(rig.launcher.now()));
    let rig = rig.restart();
    rig.reserve_ticket("T.2");
    rig.script(1, super::tests::LAUNCH_OUTPUT, 0);
    rig.launcher.round().unwrap();

    let released = rig.released();
    assert_eq!(released.len(), 1);
    assert_eq!(released[0].ticket.as_str(), TICKET);
    assert_eq!(released[0].session, None);
    // The next cloud ticket is launched in the same round.
    let followed = rig.launcher.followed();
    assert_eq!(followed.len(), 1);
    assert_eq!(followed[0].ticket.as_str(), "T.2");
    assert!(lock(&rig.launcher.state).reservations.is_empty());
}

#[test]
fn cloud_launch_e2e_a_restart_after_the_launch_turn_registers_its_session_once() {
    let rig = Rig::new("reservation-named");
    let reservation = reserved(&rig);
    let times = LaunchTimes::new(rig.launcher.now());
    let routine = CloudRoutine {
        id: "trig_1".to_owned(),
        created_at: rig.launcher.now(),
        model: None,
        revision: None,
        prompt: None,
    };
    rig.launcher.hold_reservation(&reservation, &times);
    rig.launcher
        .name_session(&reservation.ticket, &Rig::session(), &routine, &times);
    let rig = rig.restart();
    rig.launcher.round().unwrap();
    let rig = rig.restart();
    rig.launcher.round().unwrap();

    assert_eq!(lock(&rig.hub.registered).len(), 1);
    assert_eq!(rig.invocations(), 1, "only the prompt was sent");
    assert_eq!(lock(&rig.hub.launches)[0].reservation, "reservation-code");
    assert!(lock(&rig.launcher.state).reservations.is_empty());
}

#[test]
fn cloud_launch_e2e_a_finished_launch_leaves_no_reservation() {
    let rig = Rig::launched("reservation-finished");
    assert!(lock(&rig.launcher.state).reservations.is_empty());
}

#[derive(Default)]
struct Verbs(Mutex<Vec<&'static str>>);

impl crate::server::Drain for Verbs {
    fn drain(&self, _within: Duration) {
        lock(&self.0).push("drain");
    }
    fn undrain(&self) {
        lock(&self.0).push("undrain");
    }
}

#[test]
fn cloud_launch_e2e_a_restart_waits_for_the_launch_in_progress_up_to_its_limit() {
    let rig = Rig::new("reservation-drain");
    let verbs = Arc::new(Verbs::default());
    let launcher = Arc::new(rig.launcher);
    let drain = LaunchDrain {
        launcher: launcher.clone(),
        server: verbs.clone(),
    };

    let pass = launcher.gate.enter().unwrap();
    // The limit passes: the restart goes ahead over the launch.
    crate::server::Drain::drain(&drain, Duration::ZERO);
    assert!(!launcher.wait_for_launches(Duration::ZERO));
    assert!(launcher.gate.enter().is_none(), "no launch starts");
    lock(&rig.hub.next).clear();
    let asked = lock(&rig.hub.asks).len();
    launcher.round().unwrap();
    assert_eq!(lock(&rig.hub.asks).len(), asked);

    // Within the limit, the wait ends when the launch does.
    std::thread::scope(|scope| {
        let waiting = scope.spawn(|| launcher.wait_for_launches(Duration::from_secs(600)));
        drop(pass);
        assert!(waiting.join().unwrap());
    });
    crate::server::Drain::undrain(&drain);
    assert!(launcher.gate.enter().is_some());
    assert_eq!(*lock(&verbs.0), ["drain", "undrain"]);
}
