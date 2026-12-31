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
fn best_of_three_result_and_sideboard_in_the_installed_guest() {
    use crate::multiplayer_guest::room;
    use game_probe::story::{Body, Story};
    use vellum_client::ffi::{VELLUM_POINTER_MOUSE, VELLUM_POINTER_TOUCH};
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
    // Keep answering the guest's heartbeats while the installed app renders.
    let mut connection = host;
    let host = connection.outbox();
    let reader = std::thread::spawn(move || {
        while let Ok(message) = connection.receive() {
            if message == Message::Leave {
                break;
            }
        }
    });
    let session = SessionId(3);
    room.state = RoomState::Playing { session };
    host.send(&Message::Welcome { seat: 1, room }).unwrap();
    let source = include_str!("../../../../game_hud/stories/sideboard-overflow.story");
    let Body::Table(mut table) = Story::parse(source).unwrap().body else {
        panic!("expected table story")
    };
    let update = GameUpdate {
        session,
        view: table.views.pop().unwrap(),
    };
    let result = update.clone();
    host.send(&Message::Update(Box::new(update))).unwrap();
    app.wait_for("the first game result", |app| app.shows("game over"));
    assert!(!app.shows("New Game") && !app.shows("sideboard editor"));
    app.wait_for("the sideboard break", |app| app.shows("sideboard editor"));
    assert!(app.shows("main deck") && app.shows("sideboard"));
    assert!(
        app.shows("Bo  1") && app.shows("Ada  0"),
        "{:?}",
        app.names()
    );
    assert!(!app.can_press("Done"));
    assert!(!app.shows("New Game"));
    app.drag_copy("sideboard", "Forest", "main deck", VELLUM_POINTER_MOUSE);
    assert!(app.shows("Main deck 61/60"));
    app.drag_copy("main deck", "Forest", "sideboard", VELLUM_POINTER_TOUCH);
    assert!(app.shows("Main deck 60/60"));
    app.click("Serra Angel");
    app.wait_for("a legal split", |app| app.can_press("Done"));
    app.click("View Battlefield");
    app.wait_for("the final battlefield", |app| {
        app.shows("Return to Sideboard")
    });
    app.click("Return to Sideboard");
    app.wait_for("the edited deck", |app| app.shows("Main deck 61/60"));
    check_next_opening(&mut app, &host, &result);
    check_installed_match_results(&mut app, &host, result);
    app.close(dir.path());
    reader.join().unwrap();
}

fn check_next_opening(
    app: &mut TestApp,
    host: &vellum_link::Outbox<vellum_protocol::multiplayer::Message>,
    result: &vellum_protocol::GameUpdate,
) {
    use vellum_protocol::SessionId;
    use vellum_protocol::match_play::MatchPhase;
    use vellum_protocol::multiplayer::Message;
    use vellum_protocol::protocol::{Side, Status};

    let mut next = result.view.match_view.clone().unwrap();
    next.game_number += 1;
    next.phase = MatchPhase::Playing;
    next.sideboard = None;
    let mut builder = vellum_protocol::testing::ViewBuilder::new();
    builder.script(vellum_protocol::testing::ScriptBuilder::reset().build());
    let mut opening = builder.update();
    opening.session = SessionId(result.session.0 + 1);
    opening.view.turn.number = 0;
    opening.view.turn.starting = None;
    opening.view.turn.flip_winner = Some(Side::OPPONENT);
    opening.view.status = Status::Thinking;
    opening.view.match_view = Some(next);
    host.send(&Message::Update(Box::new(opening))).unwrap();
    app.wait_for("the next opening", |app| {
        app.shows("Your opponent is choosing which player will play first.")
    });
    assert!(!app.shows("Jace, the Mind Sculptor"));
    assert!(!app.shows("Opponent won the flip") && !app.shows("sideboard editor"));
}

fn check_installed_match_results(
    app: &mut TestApp,
    host: &vellum_link::Outbox<vellum_protocol::multiplayer::Message>,
    mut result: vellum_protocol::GameUpdate,
) {
    use vellum_protocol::match_play::MatchPhase::{Finished, Playing, Sideboarding};
    use vellum_protocol::match_play::MatchWins;
    use vellum_protocol::multiplayer::Message;
    use vellum_protocol::protocol::{LossReason, OutcomeView, Side, Status};

    result.view.settlement.clear();
    let loss = OutcomeView::Win {
        winner: Side::OPPONENT,
        reason: LossReason::Concede,
        by: None,
        with: Vec::new(),
    };
    let victory = OutcomeView::Win {
        winner: Side::YOU,
        reason: LossReason::Life,
        by: None,
        with: Vec::new(),
    };
    for (game_number, you, opponent, phase, outcome, label) in [
        (1, 0, 1, Sideboarding, Some(loss.clone()), "Defeat"),
        (1, 0, 0, Sideboarding, Some(OutcomeView::Draw), "Draw"),
        (2, 0, 1, Playing, None, "Game stopped"),
        (2, 2, 0, Finished, Some(victory), "Match Victory"),
        (3, 1, 2, Finished, Some(loss), "Match Defeat"),
    ] {
        let game = result.view.match_view.as_mut().unwrap();
        game.match_id.0 += 1;
        game.game_number = game_number;
        game.wins = MatchWins { you, opponent };
        game.phase = phase;
        game.last_result.clone_from(&outcome);
        result.session.0 += 2;
        result.view.status = outcome.map_or(Status::Stopped, |outcome| Status::Over { outcome });
        host.send(&Message::Update(Box::new(result.clone())))
            .unwrap();
        app.wait_for(label, |app| {
            if phase == Sideboarding {
                app.shows(label) && app.shows("sideboard editor")
            } else {
                app.shows(label) && app.can_press("New Game")
            }
        });
        assert_eq!(app.shows("New Game"), phase != Sideboarding);
    }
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
    installed_break(false);
}

#[test]
fn best_of_three_network_rejoin_guest_submits_after_the_host() {
    installed_break(true);
}

fn installed_break(host_first: bool) {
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
    edit(&mut host, "Karakas", "Murktide Regent");
    edit(&mut guest, "Murktide Regent", "Karakas");
    time.store(37, Ordering::SeqCst);
    lock_first(&mut host, &mut guest, host_first);
    guest.close(away.path());
    host.close(home.path());

    let (mut host, mut guest) = reopen(false);
    let (first, second) = submission_order(&mut host, &mut guest, host_first);
    first.wait_for("the waiting player", |app| {
        app.shows("Waiting on Your Opponent") && app.shows("1:43")
    });
    assert!(!first.can_press("Done") && !first.shows("New Game"));
    second.wait_for("the unlocked player", |app| {
        app.can_press("Done") && app.shows("1:43")
    });
    assert!(second.shows("Main deck 60/60") && !second.shows("New Game"));
    if host_first {
        second.click("Done");
    } else {
        time.store(140, Ordering::SeqCst);
    }
    game_two(&mut host, &mut guest);
    guest.close(away.path());
    host.close(home.path());

    let (mut host, mut guest) = reopen(false);
    game_two(&mut host, &mut guest);
    guest.close(away.path());
    host.close(home.path());
}

fn edit(app: &mut TestApp, own: &str, other: &str) {
    app.wait_for("the opening draft", |app| {
        app.shows("2:20") && app.can_press("Done")
    });
    assert!(app.shows(own) && !app.shows(other));
    assert!(!app.shows("New Game"));
    app.click_in("sideboard", own);
    assert!(app.shows("Main deck 61/60"), "{own}: {:?}", app.names());
}

fn lock_first(host: &mut TestApp, guest: &mut TestApp, host_first: bool) {
    let (first, second) = submission_order(host, guest, host_first);
    first.wait_for("elapsed time", |app| app.shows("1:43"));
    first.click("Done");
    first.wait_for("the locked seat", |app| {
        app.shows("Waiting on Your Opponent")
    });
    second.wait_for("the other clock", |app| app.shows("1:43"));
    assert!(second.can_press("Done") && second.shows("Main deck 61/60"));
}

fn submission_order<'a>(
    host: &'a mut TestApp,
    guest: &'a mut TestApp,
    host_first: bool,
) -> (&'a mut TestApp, &'a mut TestApp) {
    if host_first {
        (host, guest)
    } else {
        (guest, host)
    }
}

fn game_two(host: &mut TestApp, guest: &mut TestApp) {
    // The host lost game one. The opening replaces the score until play begins.
    for (app, prompt) in [
        (host, "Play or draw?"),
        (
            guest,
            "Your opponent is choosing which player will play first.",
        ),
    ] {
        app.wait_for("game two", |app| {
            assert!(!app.shows("New Game"));
            app.shows(prompt)
        });
        assert!(!app.shows("sideboard editor"));
        assert!(!app.shows("You won the flip") && !app.shows("Opponent won the flip"));
    }
}
