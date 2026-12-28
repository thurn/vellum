//! Deterministic `MemoryLink` tests for host `Message::Probe` handling and background peer
//! lobby discovery (`SessionCommand::WatchLobbies` / `Input::Lobbies`).

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use app_client::Input;
use app_client::command::{OpenRoom, Reply, SessionCommand};
use vellum_client::multiplayer::{Endpoint, Guest, Intervals, Peers, connect, host};
use vellum_client::session::{Live, Session, Setup};
use vellum_host::Inbox;
use vellum_link::{Invite, Link, LinkError, memory, wire};
use vellum_link_iroh::Search;
use vellum_protocol::multiplayer::{LobbyOffer, Message};
use vellum_shell::{Dirs, Profile};

const WAIT: Duration = Duration::from_secs(30);
const PING: Duration = Duration::from_secs(60);

struct HostSlot {
    relay: u8,
    links: Sender<Box<dyn Link>>,
}

/// In-memory switch routing guest dials and lobby probes by peer public key.
#[derive(Default)]
struct Mesh {
    hosts: Mutex<HashMap<[u8; 32], HostSlot>>,
    /// Every probe started, by any app.
    probes: Mutex<Vec<Probed>>,
    /// Peers whose probes answer nothing until they are cancelled.
    stuck: Mutex<HashSet<[u8; 32]>>,
    /// How many probes of a stuck peer were cancelled.
    cancelled: AtomicUsize,
}

#[derive(Clone, Copy)]
struct Probed {
    at: Instant,
    from: [u8; 32],
    preferred_relay: Option<u8>,
    other_relays: bool,
}

impl Mesh {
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
            let closed = Arc::new(AtomicBool::new(false));
            let shut = Arc::clone(&closed);
            let rx = Mutex::new(rx);
            let accept = move || -> Result<Box<dyn Link>, LinkError> {
                loop {
                    if shut.load(Ordering::SeqCst) {
                        return Err(LinkError::Closed);
                    }
                    match rx.lock().unwrap().recv_timeout(Duration::from_millis(10)) {
                        Ok(link) => return Ok(link),
                        Err(RecvTimeoutError::Timeout) => {}
                        Err(RecvTimeoutError::Disconnected) => return Err(LinkError::Closed),
                    }
                }
            };
            let close_mesh = Arc::clone(&mesh);
            Ok(Endpoint {
                invite: Invite { relay, key },
                accept: Box::new(accept),
                close: Box::new(move || {
                    closed.store(true, Ordering::SeqCst);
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

    fn probe(
        &self,
        from: [u8; 32],
        target: [u8; 32],
        search: &Search,
    ) -> Result<(Box<dyn Link>, u8), LinkError> {
        self.probes.lock().unwrap().push(Probed {
            at: Instant::now(),
            from,
            preferred_relay: search.preferred_relay,
            other_relays: search.other_relays,
        });
        if self.stuck.lock().unwrap().contains(&target) {
            until("the probe is cancelled", || search.cancel.is_cancelled());
            self.cancelled.fetch_add(1, Ordering::SeqCst);
            return Err(LinkError::Closed);
        }
        self.dial_peer(from, target)
    }

    /// The probes that the app with `key` has started.
    fn probes_from(&self, key: [u8; 32]) -> Vec<Probed> {
        let probes = self.probes.lock().unwrap();
        probes.iter().filter(|p| p.from == key).copied().collect()
    }

    /// Checks that the app with `key` starts no probe for many poll intervals.
    fn assert_no_probes(&self, key: [u8; 32]) {
        let before = self.probes_from(key).len();
        std::thread::sleep(POLL * 20);
        assert_eq!(self.probes_from(key).len(), before);
    }

    fn app(self: &Arc<Self>, data: &Path, key: [u8; 32], relay: u8) -> (Live, Receiver<Input>) {
        let (sender, inputs) = channel();
        let setup = Setup {
            data: Some(Dirs::new(data, data.join("logs"), &Profile::default())),
            ..Setup::default()
        };
        let open = self.open(key, relay);
        let mesh_for_guest = Arc::clone(self);
        let mesh_for_probe = Arc::clone(self);
        let live = setup.build_connected(Inbox::new(sender, || true), |live, data| {
            let make = move |data: Option<PathBuf>| {
                let mesh = Arc::clone(&mesh_for_guest);
                Guest::new(
                    String::new(),
                    data,
                    Box::new(move |invite, _| {
                        mesh.dial_peer(key, invite.key).map(|(link, _)| link)
                    }),
                )
                .with_home_relay(move || Some(relay))
            };
            let probe = move |peer_key: [u8; 32], search: &Search| {
                mesh_for_probe.probe(key, peer_key, search)
            };
            connect(live, data, open, make, probe).hosting_timing(
                host::Timing {
                    ping: PING,
                    hello: WAIT,
                    retry: Duration::from_millis(20),
                    ..host::Timing::default()
                },
                None,
            )
        });
        (live, inputs)
    }
}

/// The poll interval of the tests that pace their own search.
const POLL: Duration = Duration::from_millis(10);

fn until(what: &str, done: impl Fn() -> bool) {
    let deadline = Instant::now() + WAIT;
    while !done() {
        assert!(Instant::now() < deadline, "never happened: {what}");
        std::thread::sleep(Duration::from_millis(1));
    }
}

fn open_room(name: &str) -> OpenRoom {
    OpenRoom {
        options: vellum_protocol::MatchOptions::default(),
        format: None,
        seats: 2,
        deck: "dimir-hogaak".into(),
        name: name.into(),
    }
}

fn wait_room_invite(inputs: &Receiver<Input>) -> String {
    let deadline = Instant::now() + WAIT;
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        match inputs.recv_timeout(left) {
            Ok(Input::Room(room)) if !room.invite.is_empty() => return room.invite,
            Ok(_) => {}
            Err(error) => panic!("room invite never arrived: {error}"),
        }
    }
}

fn wait_room(
    inputs: &Receiver<Input>,
    wanted: impl Fn(&vellum_protocol::multiplayer::RoomView) -> bool,
) -> vellum_protocol::multiplayer::RoomView {
    let deadline = Instant::now() + WAIT;
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        match inputs.recv_timeout(left) {
            Ok(Input::Room(room)) if wanted(&room) => return room,
            Ok(_) => {}
            Err(error) => panic!("expected room view never arrived: {error}"),
        }
    }
}

fn wait_lobbies(
    inputs: &Receiver<Input>,
    wanted: impl Fn(&[LobbyOffer]) -> bool,
) -> Vec<LobbyOffer> {
    let deadline = Instant::now() + WAIT;
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        match inputs.recv_timeout(left) {
            Ok(Input::Lobbies(offers)) if wanted(&offers) => return offers,
            Ok(_) => {}
            Err(error) => panic!("expected Input::Lobbies never arrived: {error}"),
        }
    }
}

#[test]
fn known_peer_sees_open_room_and_unknown_peer_receives_none() {
    let dir = tempfile::tempdir().unwrap();
    let mesh = Arc::new(Mesh::default());

    let ada_key = [1u8; 32];
    let bo_key = [2u8; 32];
    let cy_key = [3u8; 32];

    let ada_dir = dir.path().join("ada");
    let bo_dir = dir.path().join("bo");
    let cy_dir = dir.path().join("cy");

    // Ada knows Bo, but not Cy. Bo knows Ada with no relay yet; Cy knows Ada.
    Peers::record(&ada_dir, bo_key, "Bo", None).unwrap();
    Peers::record(&bo_dir, ada_key, "Ada", None).unwrap();
    Peers::record(&cy_dir, ada_key, "Ada", Some(2)).unwrap();

    let (mut ada, ada_inputs) = mesh.app(&ada_dir, ada_key, 2);
    let (mut bo, bo_inputs) = mesh.app(&bo_dir, bo_key, 1);
    let (mut cy, cy_inputs) = mesh.app(&cy_dir, cy_key, 0);

    assert_eq!(
        ada.run(SessionCommand::OpenRoom(open_room("Ada"))),
        Reply::Done(Ok(()))
    );
    let invite = wait_room_invite(&ada_inputs);

    // Known peer Bo discovers Ada's open room and updates Ada's relay index in peers.json.
    assert_eq!(
        bo.run(SessionCommand::WatchLobbies(true)),
        Reply::Done(Ok(()))
    );
    let offers = wait_lobbies(&bo_inputs, |offers| offers.len() == 1);
    assert_eq!(
        offers,
        vec![LobbyOffer {
            invite,
            host: "Ada".into(),
            format: "constructed".into(),
            open_seats: 1,
            seats: 2,
        }]
    );
    assert_eq!(Peers::load(&bo_dir).peers[0].relay, Some(2));

    // Unknown peer Cy gets an empty lobby list (host answered Message::Lobby(None)).
    assert_eq!(
        cy.run(SessionCommand::WatchLobbies(true)),
        Reply::Done(Ok(()))
    );
    let cy_offers = wait_lobbies(&cy_inputs, |_| true);
    assert!(cy_offers.is_empty(), "{cy_offers:?}");

    // A known peer probing with a mismatched wire hash also receives Message::Lobby(None).
    let (mut link, _) = mesh.dial_peer(bo_key, ada_key).unwrap();
    link.send(&wire::encode(&Message::Probe {
        wire: "wrong-wire".into(),
    }))
    .unwrap();
    let frame = link.receive().unwrap();
    assert_eq!(
        wire::decode::<Message>(&frame).unwrap(),
        Message::Lobby(None)
    );

    assert_eq!(
        bo.run(SessionCommand::WatchLobbies(false)),
        Reply::Done(Ok(()))
    );
    assert_eq!(
        cy.run(SessionCommand::WatchLobbies(false)),
        Reply::Done(Ok(()))
    );
    cy.end();
    bo.end();
    ada.end();
}

#[test]
fn full_or_in_progress_room_returns_none() {
    let dir = tempfile::tempdir().unwrap();
    let mesh = Arc::new(Mesh::default());

    let ada_key = [11u8; 32];
    let bo_key = [12u8; 32];
    let ada_dir = dir.path().join("ada");
    let bo_dir = dir.path().join("bo");

    Peers::record(&ada_dir, bo_key, "Bo", None).unwrap();
    Peers::record(&bo_dir, ada_key, "Ada", Some(0)).unwrap();

    let (mut ada, ada_inputs) = mesh.app(&ada_dir, ada_key, 0);
    let (mut bo, bo_inputs) = mesh.app(&bo_dir, bo_key, 0);

    assert_eq!(
        ada.run(SessionCommand::OpenRoom(open_room("Ada"))),
        Reply::Done(Ok(()))
    );
    let _ = wait_room_invite(&ada_inputs);

    // Fill the only open seat with AI so the room is full (0 open seats).
    assert_eq!(
        ada.run(SessionCommand::SeatAgent {
            seat: 1,
            agent: true,
        }),
        Reply::Done(Ok(()))
    );
    let _ = wait_room(&ada_inputs, |room| {
        matches!(
            room.seats[1].player,
            vellum_protocol::multiplayer::SeatPlayer::Agent
        )
    });

    assert_eq!(
        bo.run(SessionCommand::WatchLobbies(true)),
        Reply::Done(Ok(()))
    );
    let full_offers = wait_lobbies(&bo_inputs, |_| true);
    assert!(full_offers.is_empty(), "{full_offers:?}");

    // Reopen seat 1 and wake Bo's watcher: Bo now sees the open room.
    assert_eq!(
        ada.run(SessionCommand::SeatAgent {
            seat: 1,
            agent: false,
        }),
        Reply::Done(Ok(()))
    );
    let _ = wait_room(&ada_inputs, |room| {
        matches!(
            room.seats[1].player,
            vellum_protocol::multiplayer::SeatPlayer::Open
        )
    });
    assert_eq!(
        bo.run(SessionCommand::WatchLobbies(true)),
        Reply::Done(Ok(()))
    );
    let open_offers = wait_lobbies(&bo_inputs, |offers| offers.len() == 1);
    assert_eq!(open_offers[0].open_seats, 1);

    // Fill seat 1 with AI again and start the game (in-progress room).
    assert_eq!(
        ada.run(SessionCommand::SeatAgent {
            seat: 1,
            agent: true,
        }),
        Reply::Done(Ok(()))
    );
    assert!(matches!(
        ada.run(SessionCommand::StartRoom),
        Reply::Started(Ok(()))
    ));
    let _ = wait_room(&ada_inputs, |room| {
        matches!(
            room.state,
            vellum_protocol::multiplayer::RoomState::Playing { .. }
        )
    });

    assert_eq!(
        bo.run(SessionCommand::WatchLobbies(true)),
        Reply::Done(Ok(()))
    );
    let playing_offers = wait_lobbies(&bo_inputs, <[LobbyOffer]>::is_empty);
    assert!(playing_offers.is_empty());

    // Stopping the watcher halts background probing cleanly.
    assert_eq!(
        bo.run(SessionCommand::WatchLobbies(false)),
        Reply::Done(Ok(()))
    );
    bo.end();
    ada.end();
}

#[test]
fn swapped_roles_former_guest_hosts_and_former_host_discovers_lobby() {
    let dir = tempfile::tempdir().unwrap();
    let mesh = Arc::new(Mesh::default());

    let ada_key = [21u8; 32];
    let bo_key = [22u8; 32];
    let ada_dir = dir.path().join("ada");
    let bo_dir = dir.path().join("bo");

    // Round 1: Ada hosts, Bo joins via invite so both automatically record each other in peers.json.
    {
        let (mut ada, ada_inputs) = mesh.app(&ada_dir, ada_key, 1);
        let (mut bo, bo_inputs) = mesh.app(&bo_dir, bo_key, 3);

        assert_eq!(
            ada.run(SessionCommand::OpenRoom(open_room("Ada"))),
            Reply::Done(Ok(()))
        );
        let invite = wait_room_invite(&ada_inputs);
        assert_eq!(
            bo.run(SessionCommand::Join {
                invite,
                name: "Bo".into(),
            }),
            Reply::Done(Ok(()))
        );
        let _ = wait_room(&bo_inputs, |room| room.you == 1);
        let _ = wait_room(&ada_inputs, |room| {
            matches!(
                &room.seats[1].player,
                vellum_protocol::multiplayer::SeatPlayer::Guest { name } if name == "Bo"
            )
        });
        assert_eq!(bo.run(SessionCommand::LeaveRoom), Reply::Done(Ok(())));
        bo.end();
        ada.end();
    }

    assert!(Peers::load(&ada_dir).contains(&bo_key));
    assert!(Peers::load(&bo_dir).contains(&ada_key));

    // Round 2: roles swapped — former guest Bo hosts, former host Ada discovers Bo's lobby and joins it.
    let (mut bo, bo_inputs) = mesh.app(&bo_dir, bo_key, 3);
    let (mut ada, ada_inputs) = mesh.app(&ada_dir, ada_key, 1);

    assert_eq!(
        bo.run(SessionCommand::OpenRoom(open_room("Bo"))),
        Reply::Done(Ok(()))
    );
    let bo_invite = wait_room_invite(&bo_inputs);

    assert_eq!(
        ada.run(SessionCommand::WatchLobbies(true)),
        Reply::Done(Ok(()))
    );
    let offers = wait_lobbies(&ada_inputs, |offers| offers.len() == 1);
    assert_eq!(
        offers,
        vec![LobbyOffer {
            invite: bo_invite.clone(),
            host: "Bo".into(),
            format: "constructed".into(),
            open_seats: 1,
            seats: 2,
        }]
    );

    // Joining the discovered invite stops watching and seats Ada in Bo's room.
    assert_eq!(
        ada.run(SessionCommand::Join {
            invite: offers[0].invite.clone(),
            name: "Ada".into(),
        }),
        Reply::Done(Ok(()))
    );
    let joined = wait_room(&ada_inputs, |room| room.you == 1);
    assert_eq!(joined.invite, bo_invite);

    ada.end();
    bo.end();
}

#[test]
fn no_probe_starts_while_hosting_or_joined_and_the_search_then_resumes() {
    let dir = tempfile::tempdir().unwrap();
    let mesh = Arc::new(Mesh::default());
    let ada_key = [31u8; 32];
    let bo_key = [32u8; 32];
    let cy_key = [33u8; 32];
    let ada_dir = dir.path().join("ada");
    let bo_dir = dir.path().join("bo");
    // Cy never answers, so both apps always have someone to search for.
    Peers::record(&ada_dir, cy_key, "Cy", Some(1)).unwrap();
    Peers::record(&bo_dir, cy_key, "Cy", Some(1)).unwrap();
    let intervals = Intervals {
        poll: POLL,
        longest: POLL,
        other_relays: POLL,
    };
    let (ada, ada_inputs) = mesh.app(&ada_dir, ada_key, 2);
    let (bo, bo_inputs) = mesh.app(&bo_dir, bo_key, 3);
    let (mut ada, mut bo) = (ada.probing_every(intervals), bo.probing_every(intervals));

    assert_eq!(
        ada.run(SessionCommand::OpenRoom(open_room("Ada"))),
        Reply::Done(Ok(()))
    );
    let invite = wait_room_invite(&ada_inputs);
    assert_eq!(
        ada.run(SessionCommand::WatchLobbies(true)),
        Reply::Done(Ok(()))
    );
    mesh.assert_no_probes(ada_key);

    assert_eq!(
        bo.run(SessionCommand::Join {
            invite,
            name: "Bo".into(),
        }),
        Reply::Done(Ok(()))
    );
    let _ = wait_room(&bo_inputs, |room| room.you == 1);
    let _ = wait_room(&ada_inputs, |room| {
        matches!(
            &room.seats[1].player,
            vellum_protocol::multiplayer::SeatPlayer::Guest { .. }
        )
    });
    // The host keeps the relay that the guest's Hello named.
    let ada_peers = Peers::load(&ada_dir).peers;
    let kept = ada_peers.iter().find(|peer| peer.key == bo_key).unwrap();
    assert_eq!(kept.relay, Some(3));

    assert_eq!(
        bo.run(SessionCommand::WatchLobbies(true)),
        Reply::Done(Ok(()))
    );
    mesh.assert_no_probes(bo_key);

    assert_eq!(bo.run(SessionCommand::LeaveRoom), Reply::Done(Ok(())));
    until("the search resumes", || {
        !mesh.probes_from(bo_key).is_empty()
    });
    bo.end();
    ada.end();
}

#[test]
fn hosting_cancels_the_probes_in_flight() {
    let dir = tempfile::tempdir().unwrap();
    let mesh = Arc::new(Mesh::default());
    let ada_key = [41u8; 32];
    let cy_key = [43u8; 32];
    let ada_dir = dir.path().join("ada");
    Peers::record(&ada_dir, cy_key, "Cy", Some(1)).unwrap();
    mesh.stuck.lock().unwrap().insert(cy_key);

    let (mut ada, _ada_inputs) = mesh.app(&ada_dir, ada_key, 2);
    assert_eq!(
        ada.run(SessionCommand::WatchLobbies(true)),
        Reply::Done(Ok(()))
    );
    until("a probe starts", || !mesh.probes_from(ada_key).is_empty());
    assert_eq!(
        ada.run(SessionCommand::OpenRoom(open_room("Ada"))),
        Reply::Done(Ok(()))
    );
    until("the probe is cancelled", || {
        mesh.cancelled.load(Ordering::SeqCst) == 1
    });
    ada.end();
}

#[test]
fn a_silent_peer_is_probed_less_and_less_often_until_the_page_opens_again() {
    let dir = tempfile::tempdir().unwrap();
    let mesh = Arc::new(Mesh::default());
    let ada_key = [51u8; 32];
    let cy_key = [53u8; 32];
    let ada_dir = dir.path().join("ada");
    Peers::record(&ada_dir, cy_key, "Cy", Some(1)).unwrap();

    let (ada, _ada_inputs) = mesh.app(&ada_dir, ada_key, 2);
    let mut ada = ada.probing_every(Intervals {
        poll: POLL,
        longest: POLL * 6,
        other_relays: Duration::from_secs(3600),
    });
    assert_eq!(
        ada.run(SessionCommand::WatchLobbies(true)),
        Reply::Done(Ok(()))
    );
    until("six probes", || mesh.probes_from(ada_key).len() >= 6);
    let probes = mesh.probes_from(ada_key);
    // Only lower bounds, so that a slow machine can't fail the test: the wait doubles from the
    // poll interval and stops at the longest.
    for (pair, polls) in probes.windows(2).zip([1, 2, 4, 6, 6]) {
        let gap = pair[1].at - pair[0].at;
        assert!(gap >= POLL * polls, "{gap:?} is under {polls} polls");
    }
    assert!(probes.iter().all(|p| p.preferred_relay == Some(1)));
    let others: Vec<bool> = probes.iter().map(|p| p.other_relays).collect();
    assert_eq!(others[..6], [true, false, false, false, false, false]);

    let before = probes.len();
    assert_eq!(
        ada.run(SessionCommand::WatchLobbies(true)),
        Reply::Done(Ok(()))
    );
    until("every relay is tried again", || {
        mesh.probes_from(ada_key)[before..]
            .iter()
            .any(|p| p.other_relays)
    });
    ada.end();
}
