//! A whole game between a host app and a guest app in one process (`Live` hosting a room, and
//! `Remote`), over a `MemoryLink` and over `vellum_link_iroh` bound to loopback with relays
//! off. Both seats answer through scripted choices (the first candidate, or a seeded random
//! one); each view the guest is sent is checked for cards it may not see, and the views at the
//! end are compared with the host's. A guest whose link drops during a game dials again with
//! its key and gets its seat back.
//!
//! The iroh tests are in this binary, not `vellum_link_iroh`'s, because they need the client:
//! the package's dev-dependency is what keeps its cold build out of the other families.

use crate::pair::{Mode, Policy, Wire, play, play_with_a_drop};

fn ends(wire: Wire, mode: Mode, policy: Policy) {
    let played = play(wire, mode, policy).unwrap_or_else(|error| panic!("{error}"));
    assert!(played.host_decisions > 0, "{played:?}");
    assert!(played.guest_decisions > 0, "{played:?}");
    assert!(played.guest_views > played.guest_decisions, "{played:?}");
}

#[test]
fn memory_constructed_first_candidate() {
    ends(Wire::Memory, Mode::Constructed, Policy::First);
}

#[test]
fn memory_constructed_seeded() {
    ends(Wire::Memory, Mode::Constructed, Policy::Seeded(1));
}

#[test]
fn memory_commander_with_a_concession() {
    ends(Wire::Memory, Mode::Commander, Policy::Seeded(2));
}

#[test]
fn memory_dandan() {
    ends(Wire::Memory, Mode::Dandan, Policy::Seeded(3));
}

#[test]
fn memory_guest_that_drops_gets_its_seat_back() {
    play_with_a_drop(Wire::Memory, Mode::Constructed, Policy::Seeded(4))
        .unwrap_or_else(|error| panic!("{error}"));
}

#[test]
fn iroh_constructed_seeded() {
    ends(Wire::Iroh, Mode::Constructed, Policy::Seeded(1));
}

#[test]
fn iroh_commander_with_a_concession() {
    ends(Wire::Iroh, Mode::Commander, Policy::Seeded(2));
}

#[test]
fn iroh_dandan() {
    ends(Wire::Iroh, Mode::Dandan, Policy::Seeded(3));
}

#[test]
fn iroh_guest_that_drops_gets_its_seat_back() {
    play_with_a_drop(Wire::Iroh, Mode::Constructed, Policy::Seeded(4))
        .unwrap_or_else(|error| panic!("{error}"));
}
