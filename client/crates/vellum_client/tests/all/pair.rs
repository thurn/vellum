//! A host app and a guest app in one process, playing a game to its end through scripted
//! choices. The host is a `Live` hosting a room (`Hosting`), the guest is a `Remote`, and the
//! link between them is a `MemoryLink` or `vellum_link_iroh` bound to loopback with relays off.
//!
//! The `multiplayer` tests and `just mp-pair` (the `mp_pair` example) share this file, so that
//! the command plays the same game the tests check.

#![allow(
    dead_code,
    reason = "the tests and the example each use a different part of this file"
)]

use std::collections::HashSet;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU16, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use app_client::Input;
use app_client::command::{OpenRoom, Reply, SessionCommand};
use game_art::faces::FaceList;
use vellum_client::multiplayer::{Attempt, Dial, Endpoint, Guest, Open, Remote, Timing};
use vellum_client::session::{Live, Session};
use vellum_host::Inbox;
use vellum_link::{Invite, Link, LinkError, LinkSender, PeerInfo, memory, wire};
use vellum_link_iroh::{Identity, IrohHost, IrohLink, Network};
use vellum_net::Limits;
use vellum_protocol::SessionError;
use vellum_protocol::ipc::ChooseRequest;
use vellum_protocol::multiplayer::{Message, RoomView};
use vellum_protocol::protocol::{
    CandidateIndex, DecisionId, ObjectId, ObjectView, OutcomeView, PlayerView, Side, Status,
    ZoneName,
};
use vellum_shell::{Dirs, Profile};

/// How long a whole game may take before the run fails.
pub const GAME_LIMIT: Duration = Duration::from_secs(150);
/// How long one step of the room (a guest joining, a start) may take.
const STEP_LIMIT: Duration = Duration::from_secs(30);
/// Limits short enough that a dial that fails to connect ends the run soon.
const LIMITS: Limits = Limits::new(10, 10, 20);

/// The link between the apps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wire {
    Memory,
    Iroh,
}

/// The game the host's room is opened for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Two constructed decklists, one seat for each app.
    Constructed,
    /// A Commander game of the two apps, which the guest concedes after some decisions.
    Commander,
    /// One library and graveyard for both apps.
    Dandan,
}

impl Mode {
    fn seats(self) -> u8 {
        match self {
            Mode::Constructed | Mode::Commander | Mode::Dandan => 2,
        }
    }

    /// The format `OpenRoom` names, the host's deck and the guest's (none where the format
    /// has no deck choice).
    fn setup(self) -> (Option<&'static str>, &'static str, Option<&'static str>) {
        match self {
            Mode::Constructed => (None, "dimir-hogaak", Some("legacy-eldrazi-aggro")),
            Mode::Commander => (
                Some("commander"),
                "commander-urza",
                Some("commander-adeline"),
            ),
            Mode::Dandan => (None, "forgetful-fish", None),
        }
    }
}

/// How a seat picks among a decision's candidates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Policy {
    /// Always the first.
    First,
    /// A pseudo-random one, from this seed and the seat.
    Seeded(u64),
}

/// Which seat is which app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who {
    Host,
    Guest,
    /// An AI seat, which only wins.
    Agent,
}

/// What a finished game showed.
#[derive(Debug)]
pub struct Played {
    /// The seat that won, or none for a draw.
    pub winner: Option<Who>,
    /// The decisions each app answered.
    pub host_decisions: usize,
    pub guest_decisions: usize,
    /// The views the guest was sent.
    pub guest_views: usize,
}

/// A deterministic stream of numbers (xorshift), so a seeded run repeats its choices.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

/// One app's end of the game: where its views arrive, and what it has answered.
struct Player {
    inputs: Receiver<Input>,
    /// For the guest: the cards it was shown that it may not see, unless the host saw them too.
    suspects: Vec<(ObjectId, String)>,
    /// For the host: every slot its views have named.
    named: HashSet<ObjectId>,
    policy: Policy,
    /// Concede once this many decisions are answered: a Commander game between random choices
    /// would otherwise last for minutes.
    concede_after: Option<usize>,
    rng: Rng,
    answered: Option<DecisionId>,
    /// Whether the test cuts this app's link, so that a choice can meet the cut link. The app is
    /// asked again once it has its seat back.
    link_is_cut: bool,
    decisions: usize,
    views: usize,
    /// The face list the seat's client was last given (`Input::Cards`), and the first card a view
    /// named that it had no face for, which that client would draw as the card back.
    faces: FaceList,
    faceless: Option<String>,
    last: Option<PlayerView>,
    over: Option<OutcomeView>,
}

impl Player {
    fn new(who: Who, inputs: Receiver<Input>, policy: Policy) -> Self {
        let mixed = match policy {
            Policy::First => 1,
            Policy::Seeded(seed) => seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1,
        };
        let skew = if who == Who::Host { 0 } else { 0xD1B5_4A32 };

        Self {
            inputs,
            suspects: Vec::new(),
            named: HashSet::new(),
            policy,
            concede_after: None,
            rng: Rng(mixed ^ skew | 1),
            answered: None,
            link_is_cut: false,
            decisions: 0,
            views: 0,
            faces: FaceList::default(),
            faceless: None,
            last: None,
            over: None,
        }
    }

    fn pick(&mut self, candidates: usize) -> CandidateIndex {
        let at = match self.policy {
            Policy::First => 0,
            Policy::Seeded(_) => self.rng.next() as usize % candidates,
        };
        CandidateIndex(u16::try_from(at).unwrap_or(0))
    }
}

/// The apps of one game.
struct Apps {
    host: Live,
    guest: Remote,
    host_player: Player,
    guest_player: Player,
    seats: usize,
}

/// The wire a game's link runs over, as the host's endpoint and the guest's dial.
struct Transport {
    open: Open,
    dial: Dial,
}

/// A guest's link that also sends the deck and the ready the room needs once the first
/// message (the `Hello`) has gone, since the guest's session has no command for them yet.
/// A `Connection` sends through a handle from `try_clone_sender`, so the handle does it.
struct Joining {
    inner: Box<dyn Link>,
    after_hello: Arc<Mutex<Vec<Message>>>,
}

struct Priming {
    inner: Box<dyn LinkSender>,
    after_hello: Arc<Mutex<Vec<Message>>>,
}

impl LinkSender for Priming {
    fn send(&mut self, frame: &[u8]) -> Result<(), LinkError> {
        self.inner.send(frame)?;
        let rest = std::mem::take(&mut *self.after_hello.lock().unwrap());
        for message in rest {
            self.inner.send(&wire::encode(&message))?;
        }
        Ok(())
    }

    fn close(&self) -> Result<(), LinkError> {
        self.inner.close()
    }
}

impl Link for Joining {
    fn send(&mut self, frame: &[u8]) -> Result<(), LinkError> {
        self.inner.send(frame)
    }

    fn receive(&mut self) -> Result<Vec<u8>, LinkError> {
        self.inner.receive()
    }

    fn peer(&self) -> PeerInfo {
        self.inner.peer()
    }

    fn try_clone_sender(&self) -> Result<Box<dyn LinkSender>, LinkError> {
        Ok(Box::new(Priming {
            inner: self.inner.try_clone_sender()?,
            after_hello: Arc::clone(&self.after_hello),
        }))
    }
}

/// A way to drop the guest's link while a game is played.
#[derive(Clone, Default)]
pub struct Cut(Arc<Mutex<Option<Box<dyn LinkSender>>>>);

impl Cut {
    /// Closes the guest's link now. The guest dials again by itself.
    pub fn now(&self) {
        let link = self.0.lock().unwrap().take();
        if let Some(link) = link {
            let _ = link.close();
        }
    }
}

fn memory_network(guest_key: u8, setup: &Setup) -> Transport {
    let (links, accepted) = channel::<Box<dyn Link>>();
    let accepted = Arc::new(Mutex::new(accepted));
    let open = move |_: &Path| -> Result<Endpoint, LinkError> {
        let closed = Arc::new(AtomicBool::new(false));
        let (waiting, shut) = (Arc::clone(&accepted), Arc::clone(&closed));
        let accept = move || -> Result<Box<dyn Link>, LinkError> {
            loop {
                if shut.load(Ordering::SeqCst) {
                    return Err(LinkError::Closed);
                }
                match (waiting.lock().unwrap()).recv_timeout(Duration::from_millis(10)) {
                    Ok(link) => return Ok(link),
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => return Err(LinkError::Closed),
                }
            }
        };
        Ok(Endpoint {
            invite: Invite {
                relay: 0,
                key: [9; 32],
            },
            accept: Box::new(accept),
            close: Box::new(move || closed.store(true, Ordering::SeqCst)),
            online: Box::new(|| true),
        })
    };
    let (priming, cut) = (setup.priming.clone(), setup.cut.clone());
    let dial = move |_: &Invite, _: &Attempt| -> Result<Box<dyn Link>, LinkError> {
        let (guest, host) = memory::pair();
        links
            .send(Box::new(host.with_peer_key([guest_key; 32])))
            .map_err(|_| LinkError::Closed)?;
        Ok(joining(Box::new(guest), &priming, &cut))
    };
    Transport {
        open: Arc::new(open),
        dial: Box::new(dial),
    }
}

fn iroh_network(data: &Path, setup: &Setup) -> Transport {
    let port = Arc::new(AtomicU16::new(0));
    let published = Arc::clone(&port);
    let open = move |key: &Path| -> Result<Endpoint, LinkError> {
        let (host, invite) = IrohHost::open_on(Identity::open(key)?, Network::Loopback(0), LIMITS)?;
        published.store(host.port().unwrap_or(0), Ordering::SeqCst);
        let (accepting, closing) = (host.clone(), host);
        Ok(Endpoint {
            invite,
            accept: Box::new(move || {
                accepting
                    .accept()
                    .map(|link| Box::new(link) as Box<dyn Link>)
            }),
            close: Box::new(move || {
                let _ = closing.close();
            }),
            online: Box::new(|| true),
        })
    };
    let key = data.join("guest.key");
    let (priming, cut) = (setup.priming.clone(), setup.cut.clone());
    let dial = move |invite: &Invite, _: &Attempt| -> Result<Box<dyn Link>, LinkError> {
        let network = Network::Loopback(port.load(Ordering::SeqCst));
        let link = IrohLink::connect_on(Identity::open(&key)?, invite, network, LIMITS)?;
        Ok(joining(Box::new(link), &priming, &cut))
    };
    Transport {
        open: Arc::new(open),
        dial: Box::new(dial),
    }
}

/// The messages a guest sends after its `Hello` the first time it dials, and where its link
/// can be cut.
struct Setup {
    priming: Arc<Mutex<Vec<Message>>>,
    cut: Arc<Mutex<Option<Box<dyn LinkSender>>>>,
}

fn joining(
    link: Box<dyn Link>,
    priming: &Mutex<Vec<Message>>,
    cut: &Arc<Mutex<Option<Box<dyn LinkSender>>>>,
) -> Box<dyn Link> {
    *cut.lock().unwrap() = link.try_clone_sender().ok();
    let after_hello = Arc::new(Mutex::new(std::mem::take(&mut *priming.lock().unwrap())));
    Box::new(Joining {
        inner: link,
        after_hello,
    })
}

/// Opens the room, seats the guest, and starts the game, returning the apps and a handle
/// that cuts the guest's link.
fn gather(wire: Wire, mode: Mode, policy: Policy, data: &Path) -> Result<(Apps, Cut), String> {
    let (format, host_deck, guest_deck) = mode.setup();
    let mut after_hello = Vec::new();
    if let Some(deck) = guest_deck {
        after_hello.push(Message::PickDeck { deck: deck.into() });
    }
    after_hello.push(Message::Ready(true));
    let cut = Cut::default();
    let setup = Setup {
        priming: Arc::new(Mutex::new(after_hello)),
        cut: Arc::clone(&cut.0),
    };
    let network = match wire {
        Wire::Memory => memory_network(1, &setup),
        Wire::Iroh => iroh_network(data, &setup),
    };

    let (host_sender, host_inputs) = channel();
    let (guest_sender, guest_inputs) = channel();
    let dirs = Dirs::new(
        &data.join("host"),
        data.join("host").join("logs"),
        &Profile::default(),
    );
    let inbox = Inbox::new(host_sender, || true);
    let mut host = Live::with_modes(Some(dirs), inbox, crate::installed_modes::modes().games)
        .hosting_with(move |key: &Path| (network.open)(key));
    let mut guest = Guest::new("Bo".into(), Some(data.join("guest")), network.dial);
    guest.timing = Timing {
        retry: Duration::from_millis(50),
        ..Timing::default()
    };
    let mut remote = Remote::new(guest, Inbox::new(guest_sender, || true))
        .with_modes(crate::installed_modes::modes().games);

    let open = OpenRoom {
        options: vellum_protocol::MatchOptions::default(),
        format: format.map(str::to_owned),
        seats: mode.seats(),
        deck: host_deck.into(),
        name: "Ada".into(),
    };
    expect(host.run(SessionCommand::OpenRoom(open)), "open the room")?;
    let room = wait_room(&host_inputs, "the host's invite", |room| {
        !room.invite.is_empty()
    })?;
    expect(
        remote.run(SessionCommand::Join {
            invite: room.invite.clone(),
            name: "Bo".into(),
        }),
        "join the room",
    )?;
    wait_room(&guest_inputs, "the guest's welcome", |_| true)?;
    wait_room(&host_inputs, "the guest ready", |room| {
        room.seats.get(1).is_some_and(|seat| seat.ready)
    })?;
    match host.run(SessionCommand::StartRoom) {
        Reply::Started(Ok(())) => {}
        other => return Err(format!("the room did not start: {other:?}")),
    }
    let apps = Apps {
        host,
        guest: remote,
        host_player: Player::new(Who::Host, host_inputs, policy),
        guest_player: Player::new(Who::Guest, guest_inputs, policy),
        seats: usize::from(mode.seats()),
    };
    let mut apps = apps;
    if mode == Mode::Commander {
        apps.guest_player.concede_after = Some(40);
    }
    Ok((apps, cut))
}

fn expect(reply: Reply, what: &str) -> Result<(), String> {
    match reply {
        Reply::Done(Ok(())) => Ok(()),
        other => Err(format!("could not {what}: {other:?}")),
    }
}

/// The next room an app's client is shown that `wanted` accepts.
fn wait_room(
    inputs: &Receiver<Input>,
    what: &str,
    wanted: impl Fn(&RoomView) -> bool,
) -> Result<RoomView, String> {
    let deadline = Instant::now() + STEP_LIMIT;
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        match inputs.recv_timeout(left) {
            Ok(Input::Room(room)) if wanted(&room) => return Ok(room),
            Ok(Input::Failure(failure)) => return Err(format!("{what}: {failure:?}")),
            Ok(_) => {}
            Err(_) => return Err(format!("timed out waiting for {what}")),
        }
    }
}

/// An absolute seat's position, from a side as `viewer` (0 for the host) sees it.
fn seat_of(viewer: usize, side: Side, seats: usize) -> usize {
    (viewer + side.index()) % seats
}

/// The cards that `view` names though they are in a library, or in another player's hand, and
/// not in the viewer's own library (which they may have looked at). Another effect may have
/// shown such a card to every player, so a caller keeps them until the end of the game and
/// asks whether the host named each of them too.
fn hidden_names(view: &PlayerView) -> Vec<(ObjectId, String)> {
    let hidden = |object: &ObjectView| match object.zone {
        ZoneName::Library => view.shared.is_none() && object.owner != Side::YOU,
        ZoneName::Hand => object.owner != Side::YOU,
        _ => false,
    };
    (view.objects.iter())
        .filter(|object| hidden(object))
        .filter_map(|object| Some((object.slot, object.name.clone()?)))
        .collect()
}

/// At the end of the game, the guest's view and the host's agree on every object they both
/// show: its zone, and its name wherever both name it.
fn same_game(host: &PlayerView, guest: &PlayerView) -> Result<(), String> {
    for theirs in &guest.objects {
        let Some(ours) = host
            .objects
            .iter()
            .find(|object| object.slot == theirs.slot)
        else {
            return Err(format!(
                "the guest shows slot {} the host lacks",
                theirs.slot
            ));
        };
        if ours.zone != theirs.zone {
            return Err(format!(
                "slot {} is in {:?} for the host and {:?} for the guest",
                theirs.slot, ours.zone, theirs.zone
            ));
        }
        if let (Some(a), Some(b)) = (&ours.name, &theirs.name)
            && a != b
        {
            return Err(format!(
                "slot {} is {a} for the host and {b} for the guest",
                theirs.slot
            ));
        }
    }
    Ok(())
}

/// The winner an `Over` view names, as an absolute seat.
fn winner(outcome: &OutcomeView, viewer: usize, seats: usize) -> Option<usize> {
    match outcome {
        OutcomeView::Win { winner, .. } => Some(seat_of(viewer, *winner, seats)),
        _ => None,
    }
}

impl Apps {
    /// Reads what one app was sent and answers its open decision.
    fn step(&mut self, who: Who) -> Result<bool, String> {
        let (player, run): (&mut Player, &mut dyn FnMut(SessionCommand) -> Reply) = match who {
            Who::Host => (&mut self.host_player, &mut |c| self.host.run(c)),
            Who::Guest | Who::Agent => (&mut self.guest_player, &mut |c| self.guest.run(c)),
        };
        let input = match player.inputs.recv_timeout(Duration::from_millis(2)) {
            Ok(input) => input,
            Err(RecvTimeoutError::Timeout) => return Ok(false),
            Err(RecvTimeoutError::Disconnected) => return Err(format!("{who:?} has no inbox")),
        };
        match input {
            Input::Update(update) => {
                player.views += 1;
                let session = update.session;
                let view = update.view;
                if player.faceless.is_none() {
                    player.faceless = player.faces.faceless(&view).next().map(str::to_owned);
                }
                match who {
                    Who::Guest | Who::Agent => player.suspects.extend(hidden_names(&view)),
                    Who::Host => player.named.extend(
                        (view.objects.iter())
                            .filter(|object| object.name.is_some())
                            .map(|object| object.slot),
                    ),
                }
                match &view.status {
                    Status::Over { outcome } => player.over = Some(outcome.clone()),
                    Status::Deciding { decision } if player.answered != Some(decision.id) => {
                        if player.concede_after.is_some_and(|n| player.decisions >= n) {
                            player.answered = Some(decision.id);
                            player.concede_after = None;
                            match run(SessionCommand::Concede(session)) {
                                Reply::Done(Ok(())) => {}
                                other => {
                                    return Err(format!("{who:?} could not concede: {other:?}"));
                                }
                            }
                            player.last = Some(view);
                            return Ok(true);
                        }
                        let index = player.pick(decision.candidates.len().max(1));
                        let request = ChooseRequest {
                            decision: decision.id,
                            index,
                            continuation: None,
                        };
                        player.answered = Some(decision.id);
                        player.decisions += 1;
                        if let Reply::DecisionAction {
                            result: Err(error), ..
                        } = run(SessionCommand::Choose(request))
                        {
                            if !(player.link_is_cut && error == SessionError::Disconnected) {
                                return Err(format!("{who:?}'s choice was refused: {error:?}"));
                            }
                            player.answered = None;
                        }
                    }
                    _ => {}
                }
                player.last = Some(view);
            }
            Input::Cards(records) => player.faces = FaceList::from_records(&records),
            Input::MoreCards(records) => {
                player.faces.extend_records(&records);
            }
            Input::Failure(failure) => return Err(format!("{who:?} was told {failure:?}")),
            _ => {}
        }
        Ok(true)
    }

    fn finished(&self) -> bool {
        self.host_player.over.is_some() && self.guest_player.over.is_some()
    }

    /// Plays until both apps are shown the end of the game.
    fn play(&mut self, mut midway: impl FnMut(&Apps)) -> Result<Played, String> {
        let deadline = Instant::now() + GAME_LIMIT;
        while !self.finished() {
            if Instant::now() > deadline {
                return Err(format!(
                    "the game did not end within {GAME_LIMIT:?} ({} and {} decisions)",
                    self.host_player.decisions, self.guest_player.decisions
                ));
            }
            let busy = self.step(Who::Host)? | self.step(Who::Guest)?;
            midway(self);
            if !busy {
                std::thread::sleep(Duration::from_millis(1));
            }
        }
        self.result()
    }

    fn result(&self) -> Result<Played, String> {
        let (Some(ours), Some(theirs)) = (&self.host_player.over, &self.guest_player.over) else {
            return Err("a seat never saw the end".into());
        };
        let (a, b) = (winner(ours, 0, self.seats), winner(theirs, 1, self.seats));
        if a != b {
            return Err(format!("the host saw {a:?} win, the guest {b:?}"));
        }
        let (Some(host_view), Some(guest_view)) = (&self.host_player.last, &self.guest_player.last)
        else {
            return Err("a seat has no last view".into());
        };
        for (slot, name) in &self.guest_player.suspects {
            if !self.host_player.named.contains(slot) {
                return Err(format!(
                    "the guest's view names {name:?}, slot {slot}, in a library or another \
                     player's hand, and the host's never did"
                ));
            }
        }
        // Each seat's session owed its client the records of every card a view named, before the
        // view: a guest knows no decklists and feeds by name, and the host by its decklists.
        for (who, player) in [("host", &self.host_player), ("guest", &self.guest_player)] {
            if let Some(name) = &player.faceless {
                return Err(format!(
                    "the {who} was shown {name:?} but given no record of it"
                ));
            }
        }
        same_game(host_view, guest_view)?;
        Ok(Played {
            winner: a.map(|seat| match seat {
                0 => Who::Host,
                1 => Who::Guest,
                _ => Who::Agent,
            }),
            host_decisions: self.host_player.decisions,
            guest_decisions: self.guest_player.decisions,
            guest_views: self.guest_player.views,
        })
    }
}

impl Drop for Apps {
    fn drop(&mut self) {
        self.guest.end();
        self.host.end();
    }
}

/// Plays one whole game in a fresh data folder and returns what it showed.
///
/// # Errors
///
/// When a room step, a decision or the end of the game goes wrong, with the reason.
pub fn play(wire: Wire, mode: Mode, policy: Policy) -> Result<Played, String> {
    let data = tempfile::tempdir().map_err(|error| error.to_string())?;
    let (mut apps, _) = gather(wire, mode, policy, data.path())?;
    apps.play(|_| {})
}

/// As [`play`], and cuts the guest's link once the game is under way, so that the guest dials
/// again with its key and gets its seat back, and the game still ends.
///
/// # Errors
///
/// As [`play`], and when the guest's seat does not come back.
pub fn play_with_a_drop(wire: Wire, mode: Mode, policy: Policy) -> Result<Played, String> {
    let data = tempfile::tempdir().map_err(|error| error.to_string())?;
    let (mut apps, cut) = gather(wire, mode, policy, data.path())?;
    apps.guest_player.link_is_cut = true;
    let mut dropped = false;
    let played = apps.play(|apps| {
        if !dropped && apps.guest_player.decisions >= 3 {
            dropped = true;
            cut.now();
        }
    })?;
    if !dropped {
        return Err("the game ended before the guest's link was cut".into());
    }
    Ok(played)
}
