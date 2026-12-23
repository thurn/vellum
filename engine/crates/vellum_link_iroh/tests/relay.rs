//! The iroh link between two endpoints in this process with no direct path: every packet crosses
//! a relay on loopback.

use std::{
    thread,
    time::{Duration, Instant},
};

use vellum_link::{Link, Route};
use vellum_link_iroh::{Identity, IrohHost, IrohLink};
use vellum_net::Limits;
use vellum_test_relay::TestRelay;

/// Limits that only guard against a hang.
const PATIENT: Limits = Limits::new(30, 30, 60);

/// Join a guest to a host through `relay`, exchange `frames` frames of `size` bytes each way, and
/// check that both ends see the other's key over a relayed route.
fn join_and_exchange(relay: &TestRelay, frames: u8, size: usize) {
    let directory = tempfile::tempdir().unwrap();
    let host_key = Identity::open(directory.path().join("host.key")).unwrap();
    let guest_key = Identity::open(directory.path().join("guest.key")).unwrap();
    let host_public = host_key.public_key();
    let guest_public = guest_key.public_key();
    let (host, invite) = IrohHost::open_on(host_key, relay.network(), PATIENT).unwrap();
    let (mut guest, mut link) = thread::scope(|scope| {
        let accepting = scope.spawn(|| host.accept());
        let guest = IrohLink::connect_on(guest_key, &invite, relay.network(), PATIENT);
        if guest.is_err() {
            // Closing the endpoint ends the host's wait, so a failed dial fails the test.
            host.clone().close().unwrap();
        }
        let link = accepting.join().unwrap();
        (guest.unwrap(), link.unwrap())
    });

    for index in 0..frames {
        let frame = vec![index; size];
        guest.send(&frame).unwrap();
        assert_eq!(link.receive().unwrap(), frame);
        link.send(&frame).unwrap();
        assert_eq!(guest.receive().unwrap(), frame);
    }

    assert_eq!(link.peer().key, Some(guest_public));
    assert_eq!(guest.peer().key, Some(host_public));
    assert_eq!(link.peer().route, Route::Relayed);
    assert_eq!(guest.peer().route, Route::Relayed);
    host.close().unwrap();
}

#[test]
fn a_guest_joins_and_exchanges_frames_through_a_relay_alone() {
    join_and_exchange(&TestRelay::start(), 20, 1024);
}

#[test]
fn a_guest_joins_and_exchanges_frames_through_a_throttled_relay() {
    const RATE: u32 = 64 * 1024;
    let started = Instant::now();
    join_and_exchange(&TestRelay::throttled(RATE), 4, 32 * 1024);
    // Each end sends 128 KiB, which the relay takes about two seconds to read. A lower bound
    // cannot fail on a slow machine, and shows that the limit applied.
    assert!(started.elapsed() > Duration::from_secs(1));
}
