//! The iroh link between two endpoints in this process. Every test but the ignored one binds
//! both endpoints on IPv4 loopback with relays off, so no packet leaves the machine.

use std::{thread, time::Duration};

use vellum_link::{Invite, Link, LinkError, MAX_FRAME_SIZE, Route};
use vellum_link_iroh::{Identity, IrohHost, IrohLink, Network, RELAYS};
use vellum_net::Limits;

/// Limits short enough that a test which fails to connect ends soon.
const SHORT: Limits = Limits::new(5, 5, 10);

fn identities() -> (tempfile::TempDir, Identity, Identity) {
    let directory = tempfile::tempdir().unwrap();
    let host = Identity::open(directory.path().join("host.key")).unwrap();
    let guest = Identity::open(directory.path().join("guest.key")).unwrap();
    (directory, host, guest)
}

/// A host on loopback and a guest connected to it: the host, the guest's end, then the host's.
fn connected(host_key: Identity, guest_key: Identity) -> (IrohHost, IrohLink, IrohLink) {
    let (host, invite) = IrohHost::open_on(host_key, Network::Loopback(0), SHORT).unwrap();
    let port = host.port().unwrap();
    let (guest, link) = thread::scope(|scope| {
        let accepting = scope.spawn(|| host.accept());
        let guest = IrohLink::connect_on(guest_key, &invite, Network::Loopback(port), SHORT);
        if guest.is_err() {
            // Closing the endpoint ends the host's wait, so a failed dial fails the test.
            host.clone().close().unwrap();
        }
        (guest, accepting.join().unwrap())
    });
    (host, guest.unwrap(), link.unwrap())
}

#[test]
fn a_thousand_frames_cross_both_ways_and_the_host_sees_the_guests_key() {
    let (_directory, host_key, guest_key) = identities();
    let host_public = host_key.public_key();
    let guest_public = guest_key.public_key();
    let (host, mut guest, mut link) = connected(host_key, guest_key);
    drop(host);

    assert_eq!(link.peer().key, Some(guest_public));
    assert_eq!(guest.peer().key, Some(host_public));
    assert_eq!(link.peer().route, Route::Direct);

    let mut sender = guest.try_clone_sender().unwrap();
    let mut reply = link.try_clone_sender().unwrap();
    thread::scope(|scope| {
        scope.spawn(move || {
            for index in 0..1_000_u32 {
                sender.send(&index.to_be_bytes()).unwrap();
            }
        });
        scope.spawn(move || {
            for index in 0..1_000_u32 {
                reply.send(format!("reply {index}").as_bytes()).unwrap();
            }
        });
        for index in 0..1_000_u32 {
            assert_eq!(link.receive().unwrap(), index.to_be_bytes());
        }
        for index in 0..1_000_u32 {
            assert_eq!(
                guest.receive().unwrap(),
                format!("reply {index}").as_bytes()
            );
        }
    });
    assert!(link.peer().round_trip.is_some());
}

#[test]
fn frames_sent_before_a_close_still_arrive_and_an_oversized_frame_is_refused() {
    let (_directory, host_key, guest_key) = identities();
    let (_host, mut guest, mut link) = connected(host_key, guest_key);
    assert!(matches!(
        guest.send(&vec![0; MAX_FRAME_SIZE + 1]),
        Err(LinkError::Refused(_))
    ));
    guest.send(b"first").unwrap();
    assert_eq!(link.receive().unwrap(), b"first");
    link.send(b"reply").unwrap();
    link.send(b"last").unwrap();
    drop(link);
    assert_eq!(guest.receive().unwrap(), b"reply");
    assert_eq!(guest.receive().unwrap(), b"last");
    assert_eq!(guest.receive(), Err(LinkError::Closed));
}

#[test]
fn a_send_handle_closes_both_ends_while_the_link_waits() {
    let (_directory, host_key, guest_key) = identities();
    let (_host, mut guest, mut link) = connected(host_key, guest_key);
    let mut sender = link.try_clone_sender().unwrap();
    thread::scope(|scope| {
        let waiting = scope.spawn(move || {
            link.send(b"ready").unwrap();
            link.receive()
        });
        assert_eq!(guest.receive().unwrap(), b"ready");
        sender.close().unwrap();
        assert_eq!(waiting.join().unwrap(), Err(LinkError::Closed));
        assert_eq!(sender.send(b"late"), Err(LinkError::Closed));
        assert_eq!(guest.receive(), Err(LinkError::Closed));
    });
}

#[test]
fn concurrent_opens_share_one_private_identity() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("guest.key");
    let (first, second) = thread::scope(|scope| {
        let other = scope.spawn(|| Identity::open(&path).unwrap().public_key());
        (
            Identity::open(&path).unwrap().public_key(),
            other.join().unwrap(),
        )
    });
    assert_eq!(first, second);
    assert_eq!(Identity::open(&path).unwrap().public_key(), first);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(path.metadata().unwrap().permissions().mode() & 0o077, 0);
    }
    std::fs::write(&path, [0; 33]).unwrap();
    assert!(matches!(Identity::open(&path), Err(LinkError::Io(_))));
}

#[test]
fn dropping_the_last_endpoint_shuts_down_and_restarts_the_runtime_cleanly() {
    let (_directory, host_key, guest_key) = identities();
    for round in 0..2 {
        let (host, mut guest, mut link) = connected(host_key.clone(), guest_key.clone());
        let payload = format!("round-{round}");
        guest.send(payload.as_bytes()).unwrap();
        assert_eq!(link.receive().unwrap(), payload.as_bytes());
        drop(guest);
        drop(link);
        host.close().unwrap();
    }
}

#[test]
fn a_guest_gives_up_on_a_host_that_has_closed_within_its_connect_limit() {
    let (_directory, host_key, guest_key) = identities();
    let (host, invite) = IrohHost::open_on(host_key, Network::Loopback(0), SHORT).unwrap();
    let port = host.port().unwrap();
    // The invite now names a loopback port nobody listens on.
    host.close().unwrap();
    let short = Limits::new(1, 1, 2);
    assert!(matches!(
        IrohLink::connect_on(guest_key, &invite, Network::Loopback(port), short),
        Err(LinkError::Io(_))
    ));
}

#[test]
fn an_invite_naming_an_unknown_relay_is_refused_before_dialing() {
    let (_directory, host_key, guest_key) = identities();
    let invite = Invite {
        relay: u8::try_from(RELAYS.len()).unwrap(),
        key: host_key.public_key(),
    };
    assert!(matches!(
        IrohLink::connect_on(
            guest_key,
            &invite,
            Network::LoopbackRelays(Vec::new()),
            SHORT
        ),
        Err(LinkError::Refused(_))
    ));
}

#[test]
fn the_relays_are_the_pinned_iroh_default_relays_in_order() {
    let defaults: Vec<String> = iroh::defaults::prod::default_relay_map()
        .urls::<Vec<_>>()
        .into_iter()
        .map(|url| url.to_string())
        .collect();
    let mut listed: Vec<String> = RELAYS.iter().map(ToString::to_string).collect();
    listed.sort();
    let mut sorted = defaults.clone();
    sorted.sort();
    // The default map's order is not the invite's: an index here must never change.
    assert_eq!(listed, sorted);
    assert_eq!(RELAYS[0], "https://use1-1.relay.n0.iroh.link./");
}

#[test]
fn the_multiplayer_client_keeps_its_fifteen_second_connect_limit() {
    let limits = vellum_net::registered("multiplayer").expect("multiplayer is registered");
    assert_eq!(limits, Limits::MULTIPLAYER);
    assert_eq!(limits.connect, Duration::from_secs(15));
}

/// Two endpoints connect through n0's production relays. Ignored because it needs the internet:
/// run it with `--ignored` to check that `RELAYS` and the pinned iroh still reach each other.
#[test]
#[ignore = "dials n0's relays over the internet"]
fn two_endpoints_connect_through_the_relays() {
    let (_directory, host_key, guest_key) = identities();
    let guest_public = guest_key.public_key();
    let (host, invite) = IrohHost::open(host_key).unwrap();
    let parsed = Invite::parse(&invite.link()).unwrap();
    assert_eq!(parsed, invite);
    let (mut guest, mut link) = thread::scope(|scope| {
        let accepting = scope.spawn(|| host.accept().unwrap());
        let guest = IrohLink::connect(guest_key, &parsed).unwrap();
        (guest, accepting.join().unwrap())
    });
    guest.send(b"hello").unwrap();
    assert_eq!(link.receive().unwrap(), b"hello");
    link.send(b"welcome").unwrap();
    assert_eq!(guest.receive().unwrap(), b"welcome");
    assert_eq!(link.peer().key, Some(guest_public));
    println!(
        "home relay {} ({}), route {:?}, round trip {:?}",
        invite.relay,
        RELAYS[usize::from(invite.relay)],
        link.peer().route,
        link.peer().round_trip
    );
}
