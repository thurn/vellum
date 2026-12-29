//! End-to-end multiplayer lobby discovery test through `vellum_client_new`.
//!
//! Uses `connect_this_thread_with` with an in-memory mesh so two installed app instances run
//! through `vellum_client_new` -> `surface_live_feed` -> `session::Setup::build_connected`
//! without reaching the network.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::app::TestApp;
use vellum_client::multiplayer::connect::Connector;
use vellum_client::multiplayer::{Endpoint, Guest, Peers, connect, host};
use vellum_client::session::Live;
use vellum_link::{Invite, Link, LinkError, memory};
use vellum_link_iroh::Search;

const WAIT: Duration = Duration::from_secs(30);
const KEY_A: [u8; 32] = [1; 32];
const KEY_B: [u8; 32] = [2; 32];
const RELAY_A: u8 = 0;
const RELAY_B: u8 = 1;

struct HostSlot {
    relay: u8,
    links: Sender<Box<dyn Link>>,
}

/// In-memory switch routing guest dials and lobby probes by peer public key.
#[derive(Default)]
struct Mesh {
    hosts: Mutex<HashMap<[u8; 32], HostSlot>>,
}

impl Mesh {
    fn is_hosting(&self, key: [u8; 32]) -> bool {
        self.hosts.lock().unwrap().contains_key(&key)
    }

    fn open(
        self: &Arc<Self>,
        key: [u8; 32],
        relay: u8,
    ) -> impl Fn(&Path) -> Result<Endpoint, LinkError> + Send + Sync + 'static {
        let mesh = Arc::clone(self);
        move |_: &Path| {
            let (tx, rx) = channel::<Box<dyn Link>>();
            mesh.hosts
                .lock()
                .unwrap()
                .insert(key, HostSlot { relay, links: tx });
            // Removing the host drops the only sender, waking accept even with no guests.
            let accept = move || rx.recv().map_err(|_| LinkError::Closed);
            let close_mesh = Arc::clone(&mesh);
            Ok(Endpoint {
                invite: Invite { relay, key },
                accept: Box::new(accept),
                close: Box::new(move || {
                    close_mesh.hosts.lock().unwrap().remove(&key);
                }),
                online: Box::new(|| true),
            })
        }
    }

    fn dial_peer(
        &self,
        caller_key: [u8; 32],
        target_key: [u8; 32],
    ) -> Result<(Box<dyn Link>, u8), LinkError> {
        let hosts = self.hosts.lock().unwrap();
        let Some(slot) = hosts.get(&target_key) else {
            return Err(LinkError::Closed);
        };
        let (client, server) = memory::pair();
        slot.links
            .send(Box::new(server.with_peer_key(caller_key)))
            .map_err(|_| LinkError::Closed)?;
        Ok((Box::new(client.with_peer_key(target_key)), slot.relay))
    }

    fn connector(self: &Arc<Self>, key: [u8; 32], relay: u8) -> Connector {
        let mesh = Arc::clone(self);
        Arc::new(move |live: Live, data: Option<PathBuf>| {
            let open = mesh.open(key, relay);
            let mesh_for_guest = Arc::clone(&mesh);
            let mesh_for_probe = Arc::clone(&mesh);
            let make = move |data: Option<PathBuf>| {
                let mesh = Arc::clone(&mesh_for_guest);
                Guest::new(
                    String::new(),
                    data,
                    Box::new(move |invite, _| {
                        mesh.dial_peer(key, invite.key).map(|(link, _)| link)
                    }),
                )
            };
            let probe =
                move |peer_key: [u8; 32], _search: &Search| mesh_for_probe.dial_peer(key, peer_key);
            connect(live, data, open, make, probe).hosting_timing(
                host::Timing {
                    ping: Duration::from_secs(60),
                    hello: WAIT,
                    retry: Duration::from_millis(20),
                    ..host::Timing::default()
                },
                None,
            )
        })
    }
}

#[test]
fn best_of_three_room_reopens_in_the_installed_app_and_advertises_its_options() {
    use crate::multiplayer_host::{hello, host, welcomed};
    use vellum_client::session::Session;
    use vellum_link::Connection;
    use vellum_protocol::multiplayer::RoomState;
    use vellum_protocol::{MatchLength, MatchOptions};

    let _hook = crate::write_failures::hook_lock();
    let data = tempfile::tempdir().unwrap();
    let options = MatchOptions {
        match_length: MatchLength::BestOfThree,
        ante: true,
    };
    // Persist the room before opening the app so Continue exercises resume.
    let mut saved = host(data.path(), None);
    saved.open_with_options(2, options);
    saved.live.end();

    let mesh = Arc::new(Mesh::default());
    let mut app = TestApp::start(mesh.connector(KEY_A, RELAY_A), data.path());
    app.wait_for("Continue for the saved room", |app| app.shows("Continue"));
    app.click("Continue");
    app.wait_for("the reopened room's invite", |app| {
        app.shows("Copy invite link")
    });

    let (link, _) = mesh.dial_peer(KEY_B, KEY_A).unwrap();
    let guest = Connection::new(link, vellum_client::multiplayer::guest::PINGS, WAIT).unwrap();
    hello(&guest, "Bo", vellum_protocol::WIRE_HASH);
    let (seat, room) = welcomed(&guest);
    assert_eq!(seat, 1);
    assert_eq!(room.options, options);
    assert_eq!(room.state, RoomState::Gathering);
    assert!(!room.seats[1].ready);
    drop(guest);
    app.close(data.path());
}

#[test]
fn best_of_three_layout_in_the_installed_guest() {
    use crate::multiplayer_guest::room;
    use game_probe::story::{Body, Story};
    use vellum_link::Connection;
    use vellum_protocol::multiplayer::{Message, RoomState};
    use vellum_protocol::{GameUpdate, MatchLength, SessionId};

    let _hook = crate::write_failures::hook_lock();
    let dir = tempfile::tempdir().unwrap();
    let mesh = Arc::new(Mesh::default());
    let (links, incoming) = channel();
    mesh.hosts.lock().unwrap().insert(
        KEY_A,
        HostSlot {
            relay: RELAY_A,
            links,
        },
    );
    let mut app = TestApp::start(mesh.connector(KEY_B, RELAY_B), dir.path());
    app.wait_for("the start screen", |app| app.shows("Multiplayer"));
    let mut room = room(true);
    room.invite = Invite {
        key: KEY_A,
        relay: RELAY_A,
    }
    .link();
    room.options.match_length = MatchLength::BestOfThree;
    room.options.ante = true;
    super::relay_play::join(&mut app, &room.invite);
    let link = incoming.recv_timeout(WAIT).unwrap();
    let host = Connection::new(link, vellum_client::multiplayer::guest::PINGS, WAIT).unwrap();
    assert!(matches!(
        crate::multiplayer_host::next(&host),
        Message::Hello { .. }
    ));
    let session = SessionId(3);
    room.state = RoomState::Playing { session };
    host.outbox()
        .send(&Message::Welcome { seat: 1, room })
        .unwrap();
    let source = include_str!("../../../../game_hud/stories/sideboard-overflow.story");
    let Body::Table(mut table) = Story::parse(source).unwrap().body else {
        panic!("expected table story")
    };
    let update = GameUpdate {
        session,
        view: table.views.pop().unwrap(),
    };
    host.outbox()
        .send(&Message::Update(Box::new(update)))
        .unwrap();
    app.wait_for("the sideboard break", |app| app.shows("sideboard editor"));
    assert!(app.shows("main deck") && app.shows("sideboard"));
    assert!(
        app.shows("Bo  1") && app.shows("Ada  0"),
        "{:?}",
        app.names()
    );
    assert!(!app.can_press("Done"));
    assert!(!app.shows("New Game"));
    app.click("Serra Angel");
    app.wait_for("a legal split", |app| app.can_press("Done"));
    app.click("View Battlefield");
    app.wait_for("the final battlefield", |app| {
        app.shows("Return to Sideboard")
    });
    app.click("Return to Sideboard");
    app.wait_for("the edited deck", |app| app.shows("Main deck 61/60"));
    app.close(dir.path());
}

#[test]
fn best_of_three_host_setup_shows_fixed_options_to_installed_guest() {
    let _hook = crate::write_failures::hook_lock();
    let mesh = Arc::new(Mesh::default());
    let host_dir = tempfile::tempdir().unwrap();
    let guest_dir = tempfile::tempdir().unwrap();
    let mut host = TestApp::start(mesh.connector(KEY_A, RELAY_A), host_dir.path());
    host.wait_for("the Multiplayer button", |app| app.shows("Multiplayer"));
    host.click("Multiplayer");
    host.wait_for("the Host game button", |app| app.shows("Host game"));
    host.click("Host game");
    host.wait_for("the match controls", |app| app.shows("Best of 3"));
    host.click("Best of 3");
    host.click("Ante");
    host.click("Constructed");
    host.wait_for("the room invite", |app| app.shows("Copy invite link"));
    assert!(host.shows("Best of 3"));
    assert!(host.shows("Ante on"));
    assert!(!host.shows("Add seat"));

    let invite = host.copy_invite();
    let mut guest = TestApp::start(mesh.connector(KEY_B, RELAY_B), guest_dir.path());
    guest.open_invite(&invite);
    guest.wait_for("the Join game button", |app| app.shows("Join game"));
    guest.click("Join game");
    guest.wait_for("the Ready toggle", |app| app.shows("Ready"));
    assert!(guest.shows("Best of 3"));
    assert!(guest.shows("Ante on"));

    guest.close(guest_dir.path());
    host.close(host_dir.path());
}

#[test]
fn past_opponents_discover_and_join_open_lobbies_through_vellum_client_new() {
    let _hook = crate::write_failures::hook_lock();
    let mesh = Arc::new(Mesh::default());
    let dir_a = tempfile::tempdir().expect("temp dir for client A");
    let dir_b = tempfile::tempdir().expect("temp dir for client B");

    let mut client_a = TestApp::start(mesh.connector(KEY_A, RELAY_A), dir_a.path());
    let mut client_b = TestApp::start(mesh.connector(KEY_B, RELAY_B), dir_b.path());

    // 1. Client A hosts a room and Client B joins via invite link.
    client_a.wait_for("Client A Multiplayer button", |app| {
        app.shows("Multiplayer")
    });
    client_a.click("Multiplayer");
    client_a.wait_for("Client A Host game button", |app| app.shows("Host game"));
    client_a.click("Host game");
    client_a.wait_for("Client A Dandân format button", |app| app.shows("Dandân"));
    client_a.click("Dandân");
    client_a.wait_for("Client A room invite button", |app| {
        mesh.is_hosting(KEY_A) && app.shows("Copy invite link")
    });
    let invite = client_a.copy_invite();

    client_b.wait_for("Client B Multiplayer button", |app| {
        app.shows("Multiplayer")
    });
    client_b.open_invite(&invite);
    client_b.wait_for("Client B Join button", |app| app.shows("Join game"));
    client_b.click("Join game");

    client_b.wait_for("Client B in the invited room", |app| {
        app.shows("Ready") && !app.shows("Host game")
    });
    // The host records the guest before sending Welcome. The guest records the host before
    // showing the room, so both histories must already be on disk.
    assert!(Peers::load(dir_a.path()).contains(&KEY_B));
    assert!(Peers::load(dir_b.path()).contains(&KEY_A));

    // Client B leaves the room and both apps close so the hosted room shuts down cleanly.
    client_b.click("close");
    client_b.wait_for("Client B back on Multiplayer after leaving", |app| {
        app.shows("Host game")
    });
    client_b.close(dir_b.path());
    client_a.close(dir_a.path());
    assert!(!mesh.is_hosting(KEY_A));

    // 2. Restart both clients with the same data dirs; Client B hosts a brand-new room (roles swapped).
    let mut client_b = TestApp::start(mesh.connector(KEY_B, RELAY_B), dir_b.path());
    let mut client_a = TestApp::start(mesh.connector(KEY_A, RELAY_A), dir_a.path());

    client_b.wait_for("Client B Multiplayer button", |app| {
        app.shows("Multiplayer")
    });
    client_b.click("Multiplayer");
    client_b.wait_for("Client B Host game button", |app| app.shows("Host game"));
    client_b.click("Host game");
    client_b.wait_for("Client B Dandân format button", |app| app.shows("Dandân"));
    client_b.click("Dandân");
    client_b.wait_for("Client B room invite button", |app| {
        mesh.is_hosting(KEY_B) && app.shows("Copy invite link")
    });

    // 3. Client A opens Multiplayer, discovers Client B's lobby automatically, and clicks Join.
    client_a.wait_for("Client A Multiplayer button", |app| {
        app.shows("Multiplayer")
    });
    client_a.click("Multiplayer");
    client_a.wait_for("Client B's open game", |app| app.shows("Open game 1"));
    client_a.click_in("Open game 1", "Join");
    client_a.wait_for("Client A in the discovered room", |app| {
        app.shows("Ready") && !app.shows("Host game")
    });

    // This time close the guest while still connected, then close the host.
    client_a.close(dir_a.path());
    client_b.close(dir_b.path());
    assert!(!mesh.is_hosting(KEY_B));
}

// Restart both installed clients at each boundary. A recording cannot exercise
// Continue, the guest key or the two independent private views.
#[test]
fn best_of_three_rejoin_restores_the_installed_editor_wait_and_second_game() {
    use crate::multiplayer_host::{guest_match, host, start_pair};
    use app_client::command::{Reply, SessionCommand};
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::Instant;
    use vellum_client::session::Session;
    use vellum_protocol::{MatchLength, MatchOptions, match_play::MatchPhase};

    let _hook = crate::write_failures::hook_lock();
    let home = tempfile::tempdir().unwrap();
    let away = tempfile::tempdir().unwrap();
    let mesh = Arc::new(Mesh::default());
    let time = Arc::new(AtomicU64::new(0));
    let now = Instant::now();
    let options = MatchOptions {
        match_length: MatchLength::BestOfThree,
        ante: false,
    };
    let mut original = host(home.path(), None);
    original.live = original.live.room_seed(29).room_clock(move || now);
    let (mut original, guest) = start_pair(original, options, "legacy-doomsday");
    let (first, _) = guest_match(&guest, MatchPhase::Playing);
    assert_eq!(
        original.live.run(SessionCommand::Concede(first)),
        Reply::Done(Ok(()))
    );
    guest_match(&guest, MatchPhase::Sideboarding);
    drop(guest);
    original.live.end();

    // The saved guest is key 1. Resume the host on the other endpoint.
    let reopen = |first_join: bool| {
        let connector = mesh.connector(KEY_B, RELAY_B);
        let clock = Arc::clone(&time);
        let mut host = TestApp::start(
            Arc::new(move |live, data| {
                let clock = Arc::clone(&clock);
                connector(
                    live.room_clock(move || {
                        now + Duration::from_secs(clock.load(Ordering::SeqCst))
                    }),
                    data,
                )
            }),
            home.path(),
        );
        // The initial save has no clean quit marker, so startup resumes it automatically.
        if !first_join {
            host.wait_for("Continue", |app| app.can_press("Continue"));
            host.click("Continue");
        }
        host.wait_for("the resumed room", |app| {
            mesh.is_hosting(KEY_B) && (app.at_table() || app.shows("sideboard editor"))
        });
        let mut guest = TestApp::start(mesh.connector(KEY_A, RELAY_A), away.path());
        if first_join {
            super::relay_play::join(
                &mut guest,
                &Invite {
                    key: KEY_B,
                    relay: RELAY_B,
                }
                .link(),
            );
        } else {
            guest.wait_for("guest Continue", |app| app.can_press("Continue"));
            guest.click("Continue");
        }
        (host, guest)
    };
    let (mut host, mut guest) = reopen(true);
    host.wait_for("the host clock", |app| app.shows("2:20"));
    guest.wait_for("the guest clock", |app| {
        app.shows("2:20") && app.can_press("Done")
    });
    time.store(37, Ordering::SeqCst);
    guest.wait_for("elapsed time", |app| app.shows("1:43"));
    guest.click("Done");
    guest.wait_for("guest lock", |app| app.shows("Waiting on Your Opponent"));
    host.wait_for("the host clock", |app| app.shows("1:43"));
    guest.close(away.path());
    host.close(home.path());

    let (mut host, mut guest) = reopen(false);
    guest.wait_for("the waiting guest", |app| {
        app.shows("Waiting on Your Opponent") && app.shows("1:43")
    });
    host.wait_for("the unlocked host", |app| {
        app.can_press("Done") && app.shows("1:43")
    });
    time.store(140, Ordering::SeqCst);
    for app in [&mut host, &mut guest] {
        app.wait_for("game two", |app| {
            app.at_table() && !app.shows("sideboard editor")
        });
    }
    guest.close(away.path());
    host.close(home.path());

    let (mut host, mut guest) = reopen(false);
    for app in [&mut host, &mut guest] {
        app.wait_for("game two after rejoin", TestApp::at_table);
    }
    guest.close(away.path());
    host.close(home.path());
}
