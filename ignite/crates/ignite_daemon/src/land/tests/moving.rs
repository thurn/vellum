//! A pool worker's landing that the hub moves to a faster machine stops before it gates, and
//! one the hub keeps lands as before.

use ignite_core::protocol::client::Exit;
use ignite_core::protocol::hub::landing_move::MoveTarget;

use super::world;

fn jarvis() -> MoveTarget {
    MoveTarget {
        machine: "jarvis".to_owned(),
        speed: "1.0".parse().unwrap(),
        here: "0.13".parse().unwrap(),
    }
}

#[test]
fn a_moved_landing_stops_before_its_gate_and_tells_the_worker_to_release() {
    let world = world();
    world.hold("tree-01", "t.1", "cli-claude-7", &[("a.txt", "mine")]);
    *world.hub.moves_to.lock().unwrap() = Some(jarvis());
    let reply = world.land_as("tree-01", "cli-claude-7");
    assert_eq!(reply.exit, Exit::Conflict, "{}", reply.text);
    assert!(reply.text.contains("t.1 lands there"), "{}", reply.text);
    assert!(reply.text.contains("ignite release -m"), "{}", reply.text);
    assert!(world.gate.passes.lock().unwrap().is_empty());
    assert!(world.landings().is_empty());
}

#[test]
fn a_session_outside_the_pool_lands_here_even_when_a_faster_machine_has_room() {
    let world = world();
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    *world.hub.moves_to.lock().unwrap() = Some(jarvis());
    let reply = world.land_as("tree-01", "local_a");
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(world.landings().len(), 1);
}

#[test]
fn an_exact_tip_retry_rechecks_only_tests_that_read_the_moved_dependency() {
    use super::races::{CORE, IGNITE_B, cloud_ignite_change_with};

    let world = cloud_ignite_change_with(vec![
        ("rel:library", vec![CORE]),
        ("rel:downstream", vec![CORE, IGNITE_B]),
    ]);
    let other = world.clone();
    world.queue_hook(move || other.git.land_other(&[(IGNITE_B, "dependency")]));
    let reply = world.land_as("tree-01", "local_a");
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(
        *world.gate.passes.lock().unwrap(),
        [
            vec!["rel:library", "rel:downstream"],
            vec!["rel:downstream"]
        ]
    );
    let pushes = world.git.pushes();
    assert_eq!(pushes.len(), 1);
    let history = world.git.repo.lock().unwrap().history.clone();
    assert_eq!(world.git.parent_of(&pushes[0].1), Some(history[1].clone()));
}
