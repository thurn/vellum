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

#[test]
fn probe_and_lobby_messages_round_trip_over_wire() {
    use vellum_link::wire::{decode, encode};
    use vellum_protocol::multiplayer::{LobbySummary, Message};

    let cases = [
        Message::Probe {
            wire: vellum_protocol::WIRE_HASH.to_owned(),
        },
        Message::Lobby(Some(LobbySummary {
            host: "Ari".into(),
            format: "constructed".into(),
            open_seats: 1,
            seats: 2,
        })),
        Message::Lobby(None),
    ];
    for message in cases {
        let frame = encode(&message);
        assert_eq!(decode::<Message>(&frame), Ok(message));
    }
}

#[test]
fn identity_key_migrates_from_guest_key_and_legacy_host_key_resumes() {
    use app_client::command::{Reply, SessionCommand};
    use vellum_client::multiplayer::identity_key_path;
    use vellum_client::session::Session;

    let data = tempfile::tempdir().unwrap();
    let folder = data.path().join("multiplayer");
    std::fs::create_dir_all(&folder).unwrap();
    let legacy_guest = folder.join("guest.key");
    std::fs::write(&legacy_guest, b"legacy-guest-secret").unwrap();

    let identity = identity_key_path(data.path());
    assert_eq!(identity, folder.join("identity.key"));
    assert_eq!(std::fs::read(&identity).unwrap(), b"legacy-guest-secret");
    assert!(!legacy_guest.exists());

    // A legacy room.json naming `host-0.key` still resumes with `host-0.key`.
    let mut host = super::multiplayer_host::host(data.path(), None);
    host.open(2);
    host.live.end();
    let room_path = folder.join("room.json");
    let mut json: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&room_path).unwrap()).unwrap();
    json["key_file"] = "host-0.key".into();
    std::fs::write(&room_path, json.to_string()).unwrap();

    let mut resumed = super::multiplayer_host::host(data.path(), None);
    assert_eq!(
        resumed.live.run(SessionCommand::ResumeRoom),
        Reply::Done(Ok(()))
    );
    resumed.room(|room| !room.invite.is_empty());
    assert_eq!(*resumed.keys.lock().unwrap(), [folder.join("host-0.key")]);
    resumed.live.end();
}

#[test]
fn host_and_guest_record_each_other_in_peers_json() {
    use app_client::Input;
    use app_client::command::SessionCommand;
    use std::sync::mpsc::channel;
    use vellum_client::multiplayer::{Guest, Peers, Remote};
    use vellum_client::session::Session;
    use vellum_host::Inbox;
    use vellum_link::memory;

    let host_data = tempfile::tempdir().unwrap();
    let guest_data = tempfile::tempdir().unwrap();
    let mut host = super::multiplayer_host::host(host_data.path(), None);
    host.open(2);
    let invite = super::multiplayer_host::INVITE;

    let guest_key = [7u8; 32];
    let links = host.links.clone();
    let (sender, inputs) = channel();
    let guest = Guest::new(
        "Bo".into(),
        Some(guest_data.path().to_owned()),
        Box::new(move |_, _| {
            let (client, server) = memory::pair();
            links
                .send(Box::new(server.with_peer_key(guest_key)))
                .unwrap();
            Ok(Box::new(client.with_peer_key(invite.key)))
        }),
    );
    let mut remote = Remote::new(guest, Inbox::new(sender, || true));
    let _ = remote.run(SessionCommand::Join {
        invite: invite.link(),
        name: "Bo".into(),
    });
    // Wait until the guest has received Welcome/Room and shown the room.
    let deadline = std::time::Instant::now() + super::multiplayer_host::WAIT;
    while std::time::Instant::now() < deadline {
        if let Ok(Input::Room(_)) = inputs.recv_timeout(super::multiplayer_host::STEP) {
            break;
        }
    }

    let host_peers = Peers::load(host_data.path());
    assert_eq!(host_peers.peers.len(), 1);
    assert_eq!(host_peers.peers[0].key, guest_key);
    assert_eq!(host_peers.peers[0].name, "Bo");
    assert_eq!(host_peers.peers[0].relay, None);

    let guest_peers = Peers::load(guest_data.path());
    assert_eq!(guest_peers.peers.len(), 1);
    assert_eq!(guest_peers.peers[0].key, invite.key);
    assert_eq!(guest_peers.peers[0].name, "Ada");
    assert_eq!(guest_peers.peers[0].relay, Some(invite.relay));

    // Guest rename updates the host's peers.json.
    let _ = remote.run(SessionCommand::Rename("Bo-Renamed".into()));
    host.room(|room| {
        matches!(
            &room.seats[1].player,
            vellum_protocol::multiplayer::SeatPlayer::Guest { name } if name == "Bo-Renamed"
        )
    });
    let host_peers = Peers::load(host_data.path());
    assert_eq!(host_peers.peers[0].name, "Bo-Renamed");

    remote.end();
    host.live.end();
}
