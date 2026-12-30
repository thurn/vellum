//! Two landings that change Ignite's own source gate at the same time, and the first to push wins.

use std::sync::{Arc, Mutex};

use ignite_core::protocol::client::Exit;

use super::races::{CORE, IGNITE_B, cloud_ignite_change_with, judged};

/// The second landing runs from start to push while the gate of the first is running.
#[test]
fn a_second_ignite_landing_gates_beside_the_first_and_the_first_to_push_wins() {
    let world = cloud_ignite_change_with(vec![("rel:smoke", vec![CORE, IGNITE_B])]);
    world.hold("tree-02", "t.2", "local_b", &[(IGNITE_B, "theirs")]);
    let second = Arc::new(Mutex::new(None));
    let (other, slot) = (world.clone(), second.clone());
    world.queue_hook(move || {
        let lands = other.clone();
        let landing = std::thread::spawn(move || lands.land_as("tree-02", "local_b"));
        *slot.lock().unwrap() = Some(landing.join().unwrap());
        assert_eq!(other.git.pushes().len(), 1);
    });

    let first = world.land_as("tree-01", "local_a");

    let second = second.lock().unwrap().take().unwrap();
    assert_eq!(second.exit, Exit::Success, "{}", second.text);
    assert!(!second.text.contains("in pass 2 ("), "{}", second.text);
    assert_eq!(first.exit, Exit::Success, "{}", first.text);
    assert!(first.text.contains("in pass 2 ("), "{}", first.text);
    assert_eq!(judged(&world).len(), 3);
    assert_eq!(world.git.pushes().len(), 2);
}
