//! A hosted game survives a crash of the host's app, of the guest's app, or of both, at every
//! stage of the game: the lobby with the guest seated, the mulligan, mid-turn with a spell on
//! the stack, after the guest's seat was handed to the AI, between games (the game over,
//! before Play again), and after the host's console rewound the game. A guest on a new device
//! also takes a seat the host reopened.
//!
//! Each app is a `Live` built as the installed app builds it (`Setup::build_connected` through
//! `multiplayer::connect`), on its own data folder, over `MemoryLink`. A crash drops the `Live`
//! without ending its session, so no quit marker is written, and a new `Live` is built on the
//! same folder. The test first waits for the save on disk to hold the latest decision, because
//! the save is written on another thread and a crash loses what it has not written. The host's app resumes an unfinished
//! game at launch. For a lobby or a joined game, the relaunched player uses Continue, which
//! sends `ResumeRoom` or `Rejoin` respectively. A guest whose app did not crash redials by
//! itself. After recovery each seat's latest view must be the one it had before the crash,
//! and the game is played to its end.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use app_client::Input;
use app_client::command::{OpenRoom, Reply, SessionCommand};
use app_screens::screens::start::Continuable;
use vellum_client::console::ConsoleService;
use vellum_client::multiplayer::{Endpoint, Guest, connect, guest, host};
use vellum_client::session::{Live, Session, Setup};
use vellum_host::Inbox;
use vellum_link::{Invite, Link, LinkError, LinkSender, memory};
use vellum_protocol::GameUpdate;
use vellum_protocol::SessionId;
use vellum_protocol::ipc::ChooseRequest;
use vellum_protocol::multiplayer::{RoomState, RoomView};
use vellum_protocol::protocol::{CandidateIndex, DecisionId, PlayerView, Status};
use vellum_session::newest_save;
use vellum_shell::{Dirs, Profile};

const WAIT: Duration = Duration::from_secs(20);
/// How long both apps must go without a new view before the game counts as settled.
const QUIET: Duration = Duration::from_millis(300);
/// How long a wait on one app lasts before the other is looked at.
const STEP: Duration = Duration::from_millis(5);
/// Long enough that no heartbeat is due while a test runs.
const PING: Duration = Duration::from_secs(600);
/// The seed of every game the room deals, so that each run plays the same game.
const SEED: u64 = 7;
const INVITE: Invite = Invite {
    relay: 0,
    key: [9; 32],
};
const DECK: &str = "dimir-hogaak";

/// The network between the apps: the accepting end of the host app running now, and the
/// guests' ends of their links, which the test can cut.
#[derive(Default)]
struct Net {
    host: Mutex<Option<Sender<Box<dyn Link>>>>,
    /// While set, every guest's dial fails, as when its network is down.
    down: AtomicBool,
    guests: Mutex<Vec<Box<dyn LinkSender>>>,
}

impl Net {
    /// A guest's dial from the endpoint key `key`.
    fn dial(&self, key: u8) -> Result<Box<dyn Link>, LinkError> {
        if self.down.load(Ordering::SeqCst) {
            return Err(LinkError::Closed);
        }
        let host = (self.host.lock().unwrap().clone()).ok_or(LinkError::Closed)?;
        let (guest, end) = memory::pair();
        self.guests.lock().unwrap().push(guest.try_clone_sender()?);
        (host.send(Box::new(end.with_peer_key([key; 32])))).map_err(|_| LinkError::Closed)?;
        Ok(Box::new(guest))
    }

    /// Takes the guests' network down and closes their links.
    fn cut(&self) {
        self.down.store(true, Ordering::SeqCst);
        for link in self.guests.lock().unwrap().drain(..) {
            let _ = link.close();
        }
    }
}

/// One app: its session, the inputs its client is sent, and what they last showed.
struct App {
    live: Live,
    inputs: Receiver<Input>,
    update: Option<GameUpdate>,
    room: Option<RoomView>,
    /// The decision last answered, in its game.
    answered: Option<(SessionId, DecisionId)>,
    answers: usize,
    rng: u64,
}

impl App {
    fn new(data: &Path, rng: u64, connected: impl FnOnce(Live, Option<PathBuf>) -> Live) -> Self {
        let (sender, inputs) = channel();
        let setup = Setup {
            data: Some(Dirs::new(data, data.join("logs"), &Profile::default())),
            ..Setup::default()
        };
        Self {
            live: setup.build_connected(Inbox::new(sender, || true), connected),
            inputs,
            update: None,
            room: None,
            answered: None,
            answers: 0,
            rng,
        }
    }

    fn take(&mut self, input: Input) -> bool {
        match input {
            Input::Update(update) => self.update = Some(*update),
            Input::Room(room) => self.room = Some(room),
            _ => return false,
        }
        true
    }

    /// Reads the inputs its client was sent, waiting up to `wait` for the first. Whether one
    /// was a view of the game or of the room.
    fn pump(&mut self, wait: Duration) -> bool {
        let mut viewed = false;
        let mut first = Some(wait);
        loop {
            let input = match first.take() {
                Some(wait) => self.inputs.recv_timeout(wait),
                None => self
                    .inputs
                    .try_recv()
                    .map_err(|_| RecvTimeoutError::Timeout),
            };
            match input {
                Ok(input) => viewed |= self.take(input),
                Err(RecvTimeoutError::Timeout) => return viewed,
                Err(RecvTimeoutError::Disconnected) => panic!("the app's inbox closed"),
            }
        }
    }

    /// Launches the app: what the main menu's Continue goes back to, and the host the
    /// Multiplayer page offers to rejoin, read from the inputs up to the agents, which come last.
    fn launch(&mut self) -> (Option<Continuable>, Option<String>) {
        self.live.begin();
        let (mut continuable, mut rejoin) = (None, None);
        loop {
            match self.inputs.recv_timeout(WAIT).expect("the launch's inputs") {
                Input::SavedGame(offered) => continuable = Some(offered),
                Input::Multiplayer { rejoin: r, .. } => rejoin = r,
                Input::Agents(_) => return (continuable, rejoin),
                input => {
                    self.take(input);
                }
            }
        }
    }

    /// The decision its latest view leaves open and unanswered, if any.
    fn open(&self) -> Option<(SessionId, &PlayerView, DecisionId)> {
        let update = self.update.as_ref()?;
        let Status::Deciding { decision } = &update.view.status else {
            return None;
        };
        let open = (update.session, &update.view, decision.id);
        (self.answered != Some((open.0, open.2))).then_some(open)
    }

    /// Answers the open decision with a candidate picked from its seed. A stale view's
    /// decision may be refused, which the next view corrects. Whether it answered one.
    fn answer(&mut self) -> bool {
        let Some((session, view, decision)) = self.open() else {
            return false;
        };
        let Status::Deciding { decision: shown } = &view.status else {
            unreachable!("an open decision is shown")
        };
        let candidates = shown.candidates.len().max(1) as u64;
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        let index = CandidateIndex(u16::try_from(self.rng % candidates).unwrap());
        self.answered = Some((session, decision));
        self.answers += 1;
        self.live.run(SessionCommand::Choose(ChooseRequest {
            decision,
            index,
            continuation: None,
        }));
        true
    }

    /// The latest view without what only animates the change into it, which a resumed game
    /// does not repeat, and without the session its decision's id names.
    fn state(&self) -> Option<PlayerView> {
        let mut view = self.update.as_ref()?.view.clone();
        view.events.clear();
        view.script = None;
        // A decision's id names the game's session, which a resumed game replaces.
        if let Status::Deciding { decision } = &mut view.status {
            decision.id.session = SessionId(0);
        }
        Some(view)
    }

    fn over(&self) -> bool {
        (self.update.as_ref()).is_some_and(|u| matches!(u.view.status, Status::Over { .. }))
    }
}

/// The host's app on `data`, reached through `net`.
fn host_app(data: &Path, net: &Net) -> App {
    let (links, accepted) = channel::<Box<dyn Link>>();
    *net.host.lock().unwrap() = Some(links);
    let accepted = Arc::new(Mutex::new(accepted));
    let open = move |_: &Path| -> Result<Endpoint, LinkError> {
        let closed = Arc::new(AtomicBool::new(false));
        let (waiting, shut) = (Arc::clone(&accepted), Arc::clone(&closed));
        let accept = move || -> Result<Box<dyn Link>, LinkError> {
            while !shut.load(Ordering::SeqCst) {
                match (waiting.lock().unwrap()).recv_timeout(Duration::from_millis(10)) {
                    Ok(link) => return Ok(link),
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => break,
                }
            }
            Err(LinkError::Closed)
        };
        Ok(Endpoint {
            invite: INVITE,
            accept: Box::new(accept),
            close: Box::new(move || closed.store(true, Ordering::SeqCst)),
            online: Box::new(|| true),
        })
    };
    let timing = host::Timing {
        ping: PING,
        hello: WAIT,
        retry: Duration::from_millis(50),
        ..host::Timing::default()
    };
    App::new(data, 0x5EED_0001, move |live, data| {
        connect(
            live,
            data,
            open,
            |_| unreachable!("the host does not join"),
            |_, _| Err(LinkError::Closed),
        )
        .hosting_timing(timing, None)
        .room_seed(SEED)
    })
}

/// A guest's app on `data` whose endpoint key is `key`.
fn guest_app(data: &Path, net: &Arc<Net>, key: u8) -> App {
    let net = Arc::clone(net);
    App::new(data, 0x5EED_0002, move |live, data| {
        let join = move |data: Option<PathBuf>| {
            let net = Arc::clone(&net);
            let mut guest = Guest::new(String::new(), data, Box::new(move |_, _| net.dial(key)));
            guest.timing = guest::Timing {
                retry: Duration::from_millis(20),
                window: WAIT,
                slow: Duration::from_millis(100),
                ping: PING,
                ..guest::Timing::default()
            };
            guest
        };
        connect(
            live,
            data,
            |_| unreachable!("the guest does not host"),
            join,
            |_, _| Err(LinkError::Closed),
        )
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Crash {
    Guest,
    Host,
    Both,
}

/// What each seat was last shown.
#[derive(Debug, PartialEq)]
struct Seen {
    host: Option<PlayerView>,
    guest: Option<PlayerView>,
}

/// The two apps and their folders.
struct Table {
    _dir: tempfile::TempDir,
    net: Arc<Net>,
    host_data: PathBuf,
    guest_data: PathBuf,
    host: App,
    guest: App,
}

impl Table {
    /// A room of two opened by the host, with the guest seated, its deck picked and ready.
    fn lobby() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let net = Arc::new(Net::default());
        let (host_data, guest_data) = (dir.path().join("host"), dir.path().join("guest"));
        let mut host = host_app(&host_data, &net);
        let guest = guest_app(&guest_data, &net, 1);
        let open = OpenRoom {
            options: vellum_protocol::MatchOptions::default(),
            format: None,
            seats: 2,
            deck: DECK.into(),
            name: "Ada".into(),
        };
        assert_eq!(
            host.live.run(SessionCommand::OpenRoom(open)),
            Reply::Done(Ok(()))
        );
        let mut table = Self {
            _dir: dir,
            net,
            host_data,
            guest_data,
            host,
            guest,
        };
        table.host_room(|room| !room.invite.is_empty());
        let join = SessionCommand::Join {
            invite: INVITE.link(),
            name: "Bo".into(),
        };
        assert_eq!(table.guest.live.run(join), Reply::Done(Ok(())));
        table.ready();
        table
    }

    /// The guest picks its deck and is ready, and the host sees it.
    fn ready(&mut self) {
        self.guest_room(|_| true);
        for command in [
            SessionCommand::PickDeck(DECK.into()),
            SessionCommand::Ready(true),
        ] {
            assert_eq!(self.guest.live.run(command), Reply::Done(Ok(())));
        }
        self.host_room(|room| room.seats[1].ready && room.seats[1].connected);
        self.settle();
    }

    /// The lobby, and its game started.
    fn started() -> Self {
        let mut table = Self::lobby();
        table.start();
        table
    }

    fn start(&mut self) {
        assert_eq!(
            self.host.live.run(SessionCommand::StartRoom),
            Reply::Started(Ok(()))
        );
    }

    /// Waits for the host's client to be shown a room `wanted` accepts.
    fn host_room(&mut self, wanted: impl Fn(&RoomView) -> bool) {
        let deadline = Instant::now() + WAIT;
        while !self.host.room.as_ref().is_some_and(&wanted) {
            assert!(
                Instant::now() < deadline,
                "the host's room: {:?}",
                self.host.room
            );
            self.host.pump(STEP);
        }
    }

    fn guest_room(&mut self, wanted: impl Fn(&RoomView) -> bool) {
        let deadline = Instant::now() + WAIT;
        while !self.guest.room.as_ref().is_some_and(&wanted) {
            assert!(
                Instant::now() < deadline,
                "the guest's room: {:?}",
                self.guest.room
            );
            self.guest.pump(STEP);
        }
    }

    /// Waits for both clients to receive their views of the room's game. The guest's
    /// Welcome comes before its first Update, whether the host sends a cached view or
    /// publishes one as the game resumes. A host that stayed up can keep its own view.
    fn game_views(&mut self, session: SessionId) {
        let deadline = Instant::now() + WAIT;
        let delivered = |app: &App| app.update.as_ref().is_some_and(|u| u.session == session);
        while !(delivered(&self.host) && delivered(&self.guest)) {
            assert!(
                Instant::now() < deadline,
                "game {session:?} did not reach both seats: host {:?}, guest {:?}",
                self.host
                    .update
                    .as_ref()
                    .map(|u| (u.session, &u.view.status)),
                self.guest
                    .update
                    .as_ref()
                    .map(|u| (u.session, &u.view.status)),
            );
            self.host.pump(STEP);
            self.guest.pump(STEP);
        }
    }

    /// Reads both apps' inputs until neither is shown a new view for `QUIET`.
    fn settle(&mut self) {
        let mut quiet = Instant::now();
        let deadline = quiet + WAIT;
        while quiet.elapsed() < QUIET {
            assert!(Instant::now() < deadline, "the apps never settled");
            if self.host.pump(STEP) | self.guest.pump(STEP) {
                quiet = Instant::now();
            }
        }
    }

    /// Plays, each seat answering its own decisions, until `stop` accepts the settled table,
    /// whose open decisions are left unanswered.
    fn play_until(&mut self, stop: impl Fn(&Self) -> bool) {
        let deadline = Instant::now() + WAIT;
        loop {
            assert!(
                Instant::now() < deadline,
                "the game never reached the stage: the host's view is {:?}, answered {:?}; the \
                 guest's {:?}, answered {:?}",
                (self.host.update.as_ref()).map(|u| (u.session, &u.view.status)),
                self.host.answered,
                (self.guest.update.as_ref()).map(|u| (u.session, &u.view.status)),
                self.guest.answered,
            );
            let viewed = self.host.pump(Duration::ZERO) | self.guest.pump(Duration::ZERO);
            if stop(self) {
                self.settle();
                if stop(self) {
                    return;
                }
            }
            let answered = self.host.answer() | self.guest.answer();
            if !viewed && !answered {
                std::thread::sleep(Duration::from_millis(1));
            }
        }
    }

    fn seen(&self) -> Seen {
        Seen {
            host: self.host.state(),
            guest: self.guest.state(),
        }
    }

    /// Waits until the host's save on disk holds the latest decision of its game.
    fn saved(&self) {
        let sessions = self.host.live.sessions();
        let latest = sessions.current_replay().expect("the host's game");
        let latest = latest.to_bytes().unwrap();
        let replays = self.host_data.join("replays");
        let deadline = Instant::now() + WAIT;
        while newest_save(&replays)
            .and_then(|path| std::fs::read(path).ok())
            .is_none_or(|bytes| bytes != latest)
        {
            assert!(
                Instant::now() < deadline,
                "the latest decision was never saved"
            );
            std::thread::sleep(STEP);
        }
    }

    /// Crashes `crash`'s apps and brings the game back through startup recovery or Continue.
    /// A guest whose app survived redials by itself.
    fn crash(&mut self, crash: Crash) {
        let in_game = self.host.update.is_some();
        if in_game && crash != Crash::Guest {
            self.saved();
        }
        // Keep a surviving guest off the network until it has read the last inputs from
        // its old link. A room or game update from that link cannot mark recovery complete.
        self.net.down.store(true, Ordering::SeqCst);
        self.host.room = None;
        if crash != Crash::Host {
            self.guest = guest_app(&self.guest_data, &self.net, 1);
        }
        if crash != Crash::Guest {
            self.host = host_app(&self.host_data, &self.net);
        }
        if crash == Crash::Host {
            self.guest_room(|room| !room.seats[1].connected);
            self.guest.room = None;
            self.guest.update = None;
        }
        if crash != Crash::Guest {
            assert_eq!(self.host.launch().0, Some(Continuable::Hosted), "{crash:?}");
            // Launch already resumes an unfinished hosted game. Only a lobby still needs
            // Continue, so a reconnecting guest sees a single game session after a crash.
            if !in_game {
                let reply = self.host.live.run(SessionCommand::ResumeRoom);
                assert_eq!(reply, Reply::Done(Ok(())), "{crash:?}");
            }
        }
        self.net.down.store(false, Ordering::SeqCst);
        if crash != Crash::Host {
            let host = Continuable::Joined { host: "Ada".into() };
            assert_eq!(self.guest.launch().0, Some(host), "{crash:?}");
            let reply = self
                .guest
                .live
                .run(SessionCommand::Rejoin { name: "Bo".into() });
            assert_eq!(reply, Reply::Done(Ok(())), "{crash:?}");
        }
        self.host_room(|room| room.seats[1].connected);
        self.guest_room(|room| room.seats[1].connected);
        if in_game {
            let RoomState::Playing { session } = self.host.room.as_ref().unwrap().state else {
                panic!("the host's room should be playing after {crash:?}");
            };
            self.game_views(session);
        }
    }

    /// Plays some decisions, then the guest concedes, and both seats are shown the end.
    fn finish(&mut self) {
        let answered = self.host.answers + self.guest.answers;
        self.play_until(|t| t.host.answers + t.guest.answers >= answered + 4);
        let session = (self.guest.update.as_ref()).expect("the guest is shown the game");
        let concede = SessionCommand::Concede(session.session);
        assert_eq!(self.guest.live.run(concede), Reply::Done(Ok(())));
        let deadline = Instant::now() + WAIT;
        while !(self.host.over() && self.guest.over()) {
            assert!(Instant::now() < deadline, "a seat never saw the end");
            self.host.pump(STEP);
            self.guest.pump(STEP);
        }
    }

    /// Crashes `crash`'s apps, brings the game back and checks that each seat sees what it saw
    /// before, then plays it to its end.
    fn recovers(mut self, crash: Crash) {
        let before = self.seen();
        assert!(before.host.is_some() && before.guest.is_some());
        self.crash(crash);
        assert_eq!(self.seen(), before, "after {crash:?} crashed");
        self.finish();
    }

    /// Whether either seat is deciding, with nothing on its view's stack unless `stack`.
    fn deciding(&self, stack: bool) -> bool {
        [&self.host, &self.guest].iter().any(|app| {
            app.open()
                .is_some_and(|(_, view, _)| !stack || !view.stack.is_empty())
        })
    }
}

fn a_lobby_with_its_guest_seated(crash: Crash) {
    let mut table = Table::lobby();
    let rooms = (table.host.room.clone(), table.guest.room.clone());
    table.crash(crash);
    // The guest is ready again only once it says so.
    let seated = |room: &Option<RoomView>| {
        let mut room = room.clone().expect("a room is shown");
        room.seats.iter_mut().for_each(|seat| seat.ready = false);
        room
    };
    assert_eq!(seated(&table.host.room), seated(&rooms.0), "{crash:?}");
    assert_eq!(seated(&table.guest.room), seated(&rooms.1), "{crash:?}");
    table.ready();
    table.start();
    table.finish();
}

fn a_mulligan(crash: Crash) {
    let mut table = Table::started();
    table.play_until(|t| t.deciding(false));
    table.recovers(crash);
}

fn a_spell_on_the_stack(crash: Crash) {
    let mut table = Table::started();
    table.play_until(|t| t.deciding(true));
    table.recovers(crash);
}

fn a_seat_handed_to_the_ai(crash: Crash) {
    let mut table = Table::started();
    table.play_until(|t| t.host.answers >= 2 && t.host.open().is_some());
    table.net.cut();
    table.host_room(|room| !room.seats[1].connected);
    let handed = table.host.live.run(SessionCommand::LetAgentPlay(1));
    assert_eq!(handed, Reply::Done(Ok(())));
    table.settle();
    table.recovers(crash);
}

fn a_rewound_game(crash: Crash) {
    let mut table = Table::started();
    table.play_until(|t| t.host.answers >= 3 && t.host.open().is_some());
    let (sender, _inputs) = channel();
    let console = ConsoleService::new(
        table.host.live.console_sessions(),
        Inbox::new(sender, || true),
        Some(table.host_data.join("replays")),
    );
    let reply = console.run("rewind decision 1");
    assert!(reply.ok, "{}", reply.to_plain_text());
    table.play_until(|t| t.deciding(false));
    table.recovers(crash);
}

/// Between games the finished game is not offered: Continue goes back only to an unfinished
/// one. A guest whose app crashed rejoins the open room from the Multiplayer page, sees the end
/// it saw before, and plays again when the host does. A host's crash ends the room.
fn between_games(crash: Crash) {
    let mut table = Table::started();
    table.finish();
    table.settle();
    let before = table.seen();
    table.host.room = None;
    if crash != Crash::Host {
        table.guest = guest_app(&table.guest_data, &table.net, 1);
        let host = Some("Ada".to_owned());
        assert_eq!(table.guest.launch(), (None, host), "{crash:?}");
    }
    if crash != Crash::Guest {
        table.host = host_app(&table.host_data, &table.net);
        assert_eq!(table.host.launch(), (None, None), "{crash:?}");
        return;
    }
    let rejoin = SessionCommand::Rejoin { name: "Bo".into() };
    assert_eq!(table.guest.live.run(rejoin), Reply::Done(Ok(())));
    table.host_room(|room| room.seats[1].connected);
    table.game_views(table.host.update.as_ref().unwrap().session);
    assert_eq!(table.seen(), before);
    assert_eq!(
        table.host.live.run(SessionCommand::PlayAgain),
        Reply::Done(Ok(()))
    );
    table.guest_room(|room| room.state == RoomState::Gathering);
    table.ready();
    table.start();
    table.finish();
}

#[test]
fn a_guest_on_a_new_device_takes_the_reopened_seat_and_plays_on() {
    let mut table = Table::started();
    table.play_until(|t| t.host.answers >= 2 && t.deciding(false));
    let before = table.seen();
    table.host.room = None;
    let fresh = table.guest_data.with_file_name("new-device");
    table.guest = guest_app(&fresh, &table.net, 2);
    table.host_room(|room| !room.seats[1].connected);
    let reopen = table.host.live.run(SessionCommand::ReopenSeat(1));
    assert_eq!(reopen, Reply::Done(Ok(())));
    assert_eq!(
        table.guest.launch().0,
        None,
        "a new device has no game to continue"
    );
    let join = SessionCommand::Join {
        invite: INVITE.link(),
        name: "Bo".into(),
    };
    assert_eq!(table.guest.live.run(join), Reply::Done(Ok(())));
    table.host_room(|room| room.seats[1].connected);
    table.game_views(table.host.update.as_ref().unwrap().session);
    assert_eq!(table.seen(), before);
    table.finish();
}

#[test]
fn a_lobby_with_its_guest_seated_survives_a_guest_crash() {
    a_lobby_with_its_guest_seated(Crash::Guest);
}

#[test]
fn a_lobby_with_its_guest_seated_survives_a_host_crash() {
    a_lobby_with_its_guest_seated(Crash::Host);
}

#[test]
fn a_lobby_with_its_guest_seated_survives_both_crash() {
    a_lobby_with_its_guest_seated(Crash::Both);
}

/// The session thread drops its `Live` this way after a panic. A game left running would keep
/// writing the save that the next `Live` resumes.
#[test]
fn a_host_dropped_without_ending_lets_go_of_its_sessions() {
    let Table { host, .. } = Table::lobby();
    let sessions = Arc::downgrade(&host.live.sessions());
    drop(host);
    assert!(sessions.upgrade().is_none());
}

#[test]
fn a_mulligan_survives_a_guest_crash() {
    a_mulligan(Crash::Guest);
}

#[test]
fn a_mulligan_survives_a_host_crash() {
    a_mulligan(Crash::Host);
}

#[test]
fn a_mulligan_survives_both_crash() {
    a_mulligan(Crash::Both);
}

#[test]
fn a_spell_on_the_stack_survives_a_guest_crash() {
    a_spell_on_the_stack(Crash::Guest);
}

#[test]
fn a_spell_on_the_stack_survives_a_host_crash() {
    a_spell_on_the_stack(Crash::Host);
}

#[test]
fn a_spell_on_the_stack_survives_both_crash() {
    a_spell_on_the_stack(Crash::Both);
}

#[test]
fn a_seat_handed_to_the_ai_survives_a_guest_crash() {
    a_seat_handed_to_the_ai(Crash::Guest);
}

#[test]
fn a_seat_handed_to_the_ai_survives_a_host_crash() {
    a_seat_handed_to_the_ai(Crash::Host);
}

#[test]
fn a_seat_handed_to_the_ai_survives_both_crash() {
    a_seat_handed_to_the_ai(Crash::Both);
}

#[test]
fn a_rewound_game_survives_a_guest_crash() {
    a_rewound_game(Crash::Guest);
}

#[test]
fn a_rewound_game_survives_a_host_crash() {
    a_rewound_game(Crash::Host);
}

#[test]
fn a_rewound_game_survives_both_crash() {
    a_rewound_game(Crash::Both);
}

#[test]
fn between_games_a_guest_crash() {
    between_games(Crash::Guest);
}

#[test]
fn between_games_a_host_crash() {
    between_games(Crash::Host);
}

#[test]
fn between_games_both_crash() {
    between_games(Crash::Both);
}
