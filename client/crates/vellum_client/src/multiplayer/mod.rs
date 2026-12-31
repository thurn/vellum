//! Games between several players' apps: the host's room and its guests' links ([`host`]), and
//! the guest's session ([`guest`]), which plays a game another player's app hosts.

mod attempt;
pub mod connect;
pub mod discover;
pub mod guest;
pub mod host;
mod links;
pub mod peers;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use app_client::command::{OpenRoom, Reply, SessionCommand, SessionError};
use app_client::{Input, JoinFailure};
use app_screens::screens::start::Continuable;
use vellum_host::Inbox;
use vellum_protocol::match_play::MatchId;
use vellum_protocol::{GameUpdate, MatchLength, SessionId};
use vellum_session::{Seat, Sessions};

pub use attempt::Attempt;
pub use connect::{
    IDENTITY_KEY_FILE, connect, connect_endpoints, connect_iroh, identity_key_path, probe_iroh,
};
pub use discover::{Intervals, Probe};
pub use guest::{Dial, Guest, JoinedWatch, Last, Remote, Timing};
pub use host::{Accept, Endpoint, Hosting, Open};
pub use peers::{MAX_PEERS, Peer, Peers};

use crate::cards::CardFeed;
use crate::session::{Live, Session};
use host::Room;

/// The game `Live` has joined as a guest, if any, and how it makes a guest when asked to
/// join one.
#[derive(Default)]
pub(crate) struct Joining {
    make: Option<Box<dyn FnMut() -> Guest>>,
    remote: Option<Remote>,
    watch: JoinedWatch,
}

impl Joining {
    /// The reply to `command` when it joins a game or is for the game joined, or `None` for
    /// the local session to answer it, as it does while a join is still in progress. `local` is
    /// the feed of the local games, whose cards a joined game replaces.
    pub(crate) fn run(
        &mut self,
        inbox: &Inbox,
        local: &CardFeed,
        command: &SessionCommand,
        open_game: bool,
        modes: crate::session::ModeFactory,
    ) -> Option<Reply> {
        let (text, name) = match command {
            SessionCommand::Join { invite, name } => (Some(invite.as_str()), name.as_str()),
            SessionCommand::Rejoin { name } => (None, name.as_str()),
            // With no join in progress there is nothing to cancel.
            SessionCommand::CancelJoin => {
                return Some(match &mut self.remote {
                    Some(remote) => remote.run(SessionCommand::CancelJoin),
                    None => Reply::Done(Ok(())),
                });
            }
            _ => {
                return match &mut self.remote {
                    Some(remote) if remote.is_joined() => Some(remote.run(command.clone())),
                    _ => None,
                };
            }
        };
        let Some(make) = &mut self.make else {
            return Some(Reply::Done(Err(SessionError::Disconnected)));
        };
        // The new join replaces the last one, even when it fails at once.
        self.remote = None;
        let mut guest = make();
        guest.module_versions = modes.module_versions;
        guest.name = if name.trim().is_empty() {
            "Player".to_owned()
        } else {
            name.trim().to_owned()
        };
        let kind = match text {
            None => attempt::Kind::Rejoin,
            Some(_) if open_game => attempt::Kind::OpenGame,
            Some(_) => attempt::Kind::Join,
        };
        // Rejoin joins the invite that `last.json` keeps, as `Join` joins the one it carries.
        let saved = || Some(Last::read(guest.data.as_deref()?)?.invite);
        let Some(text) = text.map(str::to_owned).or_else(saved) else {
            let attempt = Attempt::start(kind);
            guest::join_failed(inbox, &attempt, JoinFailure::BadInvite, None);
            return Some(Reply::Done(Ok(())));
        };
        let remote = Remote::new(guest, inbox.clone())
            .with_modes(modes)
            .pressed(kind)
            .watched(self.watch.clone())
            .replacing(local.clone());
        let remote = self.remote.insert(remote);
        Some(remote.run(SessionCommand::Join {
            invite: text,
            name: String::new(),
        }))
    }

    pub(crate) fn end(&mut self) {
        if let Some(mut remote) = self.remote.take() {
            remote.end();
        }
    }

    /// Shows whether a game is joined, to threads without access to this session.
    pub(crate) fn watch(&self) -> JoinedWatch {
        self.watch.clone()
    }
}

impl Live {
    /// The same session, which joins another player's game on `SessionCommand::Join` as the
    /// guest `make` builds, and from then on sends the commands of the guest's seat to that
    /// game's host in place of answering them.
    #[must_use]
    pub fn joining_as(mut self, make: impl FnMut() -> Guest + 'static) -> Self {
        self.joining.make = Some(Box::new(make));
        self
    }
}

/// The room `Live` hosts, if any, and how it opens the endpoint guests reach.
pub(crate) struct Hosts {
    open: Option<Open>,
    current: Option<Hosting>,
    watch: Watch,
    timing: host::Timing,
    /// The release commit a guest's must match, when both name one.
    version: Option<String>,
    /// The seed every game the room starts is dealt from, or `None` for the clock's, so that a
    /// test plays the same game each run.
    seed: Option<u64>,
}

impl Default for Hosts {
    fn default() -> Self {
        Self {
            open: None,
            current: None,
            watch: Watch::default(),
            timing: host::Timing::default(),
            version: option_env!("VELLUM_COMMIT").map(str::to_owned),
            seed: None,
        }
    }
}

impl Drop for Hosts {
    /// The sessions hold the room through the callbacks that send it their views, and the room
    /// holds the sessions. Ending the room breaks that cycle. Otherwise a `Live` dropped without
    /// `Session::end`, as after its thread panicked, would leave its game running, and that game
    /// could still write the save that the next `Live` resumes.
    fn drop(&mut self) {
        self.end();
    }
}

/// Where the game's views reach the room hosted now: the host's own views, from the sessions'
/// callback, and each guest seat's (`Sessions::set_seat_views`).
#[derive(Clone, Default)]
pub(crate) struct Watch(Arc<Mutex<Option<Arc<host::Shared>>>>);

impl Watch {
    pub(crate) fn plays(&self, session: SessionId) -> bool {
        self.room().is_some_and(|room| room.plays(session))
    }

    fn room(&self) -> Option<Arc<host::Shared>> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// A view of the host's own seat.
    pub(crate) fn host_view(&self, update: &GameUpdate) {
        if let Some(room) = self.room() {
            room.host_view(update);
        }
    }

    /// A game started or resumed as `session`, saving to `replay`: the room hosted now plays
    /// it when it is the room's game, whichever path replaced the room's earlier session
    /// (the console's `rewind`, or a resume after the engine panicked).
    pub(crate) fn game_started(
        &self,
        session: SessionId,
        replay: Option<&Path>,
        match_id: Option<MatchId>,
    ) {
        let save = replay.and_then(Path::file_stem).and_then(|s| s.to_str());
        if let Some(room) = self.room() {
            room.game_started(session, save, match_id);
        }
    }
}

impl Hosts {
    /// The handle the host's own views go through.
    pub(crate) fn watch(&self) -> Watch {
        self.watch.clone()
    }

    /// Sends each guest seat's views of `sessions`' games to the room hosted then.
    pub(crate) fn install(&self, sessions: &Sessions) {
        let watch = self.watch.clone();
        sessions.set_seat_views(Box::new(move |seat: Seat, update| {
            if let Some(room) = watch.room() {
                room.seat_view(seat, update);
            }
        }));
    }

    /// Tells the Multiplayer page what it offers besides hosting and joining: the host of the
    /// last game joined, and whether the hosted game left unfinished can be resumed.
    pub(crate) fn offer(inbox: &Inbox, data: Option<&Path>) {
        let Some(data) = data else {
            return;
        };
        let rejoin = Last::read(data).map(|last| last.host);
        inbox.send(Input::Multiplayer {
            rejoin,
            resumable: resumable(data),
        });
    }

    /// Closes the room hosted now, if any, without waiting for its endpoint to close.
    fn end_later(&mut self) {
        *self.watch.0.lock().unwrap_or_else(PoisonError::into_inner) = None;
        if let Some(hosting) = self.current.take() {
            hosting.end_later();
        }
    }

    /// Closes the room hosted now, if any.
    pub(crate) fn end(&mut self) {
        *self.watch.0.lock().unwrap_or_else(PoisonError::into_inner) = None;
        if let Some(mut hosting) = self.current.take() {
            hosting.end();
        }
    }

    pub(crate) fn current(&self) -> Option<&Hosting> {
        self.current.as_ref()
    }

    fn hosting(&self) -> Result<&Hosting, SessionError> {
        self.current.as_ref().ok_or(SessionError::NotHost)
    }
}

/// The room `room.json` in `data` keeps, if the host can go back to it: a room in its lobby,
/// or one whose game is unfinished and whose save still replays.
fn resumable_room(data: &Path) -> Option<Room> {
    let room = Room::metadata(data).filter(|room| !room.over)?;
    let Some(save) = &room.save else {
        return Some(room);
    };
    let path = data.join("replays").join(format!("{save}.json"));
    let replays = if room.timed() {
        Sessions::new(&vellum_cards::CARDS, None, |_| {}).resumable_match(&path)
    } else {
        path.exists() && vellum_session::check_resume(&vellum_cards::CARDS, &path).is_ok()
    };
    replays.then_some(room)
}

/// Whether the host can go back to the room `room.json` in `data` keeps.
fn resumable(data: &Path) -> bool {
    resumable_room(data).is_some()
}

/// Whether the newest save in `data` is the unfinished game of the room `room.json` keeps, so
/// that resuming the newest game must reopen the room, never play the save alone as a
/// single-player game.
pub(crate) fn newest_is_hosted(data: &Path) -> bool {
    let Some(room) = Room::metadata(data).filter(|room| !room.over) else {
        return false;
    };
    let newest = vellum_session::newest_save(&data.join("replays"));
    let stem = newest
        .as_deref()
        .and_then(Path::file_stem)
        .and_then(|s| s.to_str());
    room.save.is_some() && room.save.as_deref() == stem
}

/// When `path` was last modified, in UTC RFC 3339 like `Room::updated` and `Last::updated`, or
/// an empty string, which is older than any time, when it cannot be read.
pub(crate) fn modified(path: &Path) -> String {
    std::fs::metadata(path)
        .and_then(|meta| meta.modified())
        .map_or_default(vellum_session::journal::utc)
}

/// When the newest save in `data`'s replay folder was last written, if it is a single-player
/// game: the hosted room's game is saved in the same folder, and Continue offers it as
/// `Hosted`, never as a single-player game. The caller has found that the newest save is
/// unfinished (`Sessions::find_latest`).
pub(crate) fn solo_save(data: &Path) -> Option<String> {
    let newest = vellum_session::newest_save(&data.join("replays"))?;
    let stem = newest.file_stem().and_then(|stem| stem.to_str());
    let hosted = Room::metadata(data).and_then(|room| room.save);
    (stem.is_some() && stem != hosted.as_deref()).then(|| modified(&newest))
}

/// What the main menu's Continue goes back to: whichever the player left last of the newest
/// unfinished single-player save (written at `solo`, if there is one), the room this app hosts
/// if it can be resumed, and the game it last joined if that is not over. Times compare as
/// strings, because all three are UTC RFC 3339 of the same form.
pub(crate) fn continuable(data: Option<&Path>, solo: Option<String>) -> Option<Continuable> {
    let mut choices: Vec<(String, Continuable)> = Vec::new();
    if let Some(at) = solo {
        choices.push((at, Continuable::Solo));
    }
    if let Some(data) = data {
        if let Some(room) = resumable_room(data) {
            choices.push((room.updated, Continuable::Hosted));
        }
        if let Some(last) = Last::read(data).filter(|last| !last.over) {
            choices.push((last.updated, Continuable::Joined { host: last.host }));
        }
    }
    // The first of equal times wins: the order above.
    choices
        .into_iter()
        .rev()
        .max_by(|a, b| a.0.cmp(&b.0))
        .map(|(_, continuable)| continuable)
}

impl Live {
    /// The same session, which hosts rooms for games of several human players on the endpoint
    /// `open` opens. Each room calls it on a thread of its own.
    #[must_use]
    pub fn hosting_with(
        mut self,
        open: impl Fn(&Path) -> Result<Endpoint, vellum_link::LinkError> + Send + Sync + 'static,
    ) -> Self {
        self.hosting.open = Some(std::sync::Arc::new(open));
        self
    }

    /// The same session, whose host waits on its guests as `timing` says and refuses a guest
    /// whose release commit is not `version` (none accepts any).
    #[must_use]
    pub fn hosting_timing(mut self, timing: host::Timing, version: Option<String>) -> Self {
        self.hosting.timing = timing;
        self.hosting.version = version;
        self
    }

    /// The same session, whose rooms deal every game from `seed` in place of the clock's.
    #[must_use]
    pub fn room_seed(mut self, seed: u64) -> Self {
        self.hosting.seed = Some(seed);
        self
    }

    /// The same session, which probes past peers in `peers.json` with `probe` when
    /// `SessionCommand::WatchLobbies(true)` arrives.
    #[must_use]
    pub fn probing_with(
        mut self,
        probe: impl Fn([u8; 32], &vellum_link_iroh::Search) -> discover::ProbeResult
        + Send
        + Sync
        + 'static,
    ) -> Self {
        self.discovery.set_probe(probe);
        self
    }

    /// The same session, which paces its search for open lobbies as `intervals` says.
    #[must_use]
    pub fn probing_every(mut self, intervals: Intervals) -> Self {
        self.discovery.set_intervals(intervals);
        self
    }

    /// Starts or stops background probing of past peers for open lobbies. No probe starts while
    /// this app hosts a room, is joining or has joined a game, and the probing resumes when that
    /// ends.
    pub(crate) fn watch_lobbies(&mut self, watch: bool) -> Reply {
        if watch {
            let data = self.recovery_data_dir().map(Path::to_owned);
            let inbox = self.inbox();
            let (room, joined) = (self.hosting.watch(), self.joining.watch());
            let busy = move || room.room().is_some() || joined.is_busy();
            self.discovery
                .start(data.as_deref(), &inbox, Arc::new(busy));
        } else {
            self.discovery.stop();
        }
        Reply::Done(Ok(()))
    }

    /// Handles lobby discovery, joining, and hosting commands before local single-player
    /// session handling.
    pub(crate) fn run_multiplayer(&mut self, command: &SessionCommand) -> Option<Reply> {
        if let &SessionCommand::WatchLobbies(watch) = command {
            return Some(self.watch_lobbies(watch));
        }
        // An invite to the room this app hosts is not dialed: a guest of one's own room would
        // be a second player in it. The host sees its room instead.
        if let SessionCommand::Join { invite, .. } = command
            && let Ok(invite) = vellum_link::Invite::parse(invite)
            && let Some(hosting) = self.hosting.current()
            && hosting.owns(&invite)
        {
            self.discovery.interrupt();
            self.joining.end();
            hosting.show();
            return Some(Reply::Done(Ok(())));
        }
        let inbox = self.inbox();
        let open_game = matches!(command, SessionCommand::Join { invite, .. }
            if self.discovery.offered(invite));
        if let Some(reply) = self
            .joining
            .run(&inbox, &self.cards, command, open_game, self.modes)
        {
            if matches!(
                command,
                SessionCommand::Join { .. } | SessionCommand::Rejoin { .. }
            ) {
                self.discovery.interrupt();
            }
            return Some(reply);
        }
        self.host(command)
    }

    /// The reply to `command` when it is one of the host's room commands, or `None`.
    pub(crate) fn host(&mut self, command: &SessionCommand) -> Option<Reply> {
        let done = |result: Result<(), SessionError>| Some(Reply::Done(result));
        match command {
            SessionCommand::OpenRoom(room) => done(self.open_room(room)),
            SessionCommand::ResumeRoom => done(self.resume_room()),
            &SessionCommand::SeatAgent { seat, agent } => done(
                self.hosting
                    .hosting()
                    .and_then(|h| h.set_agent(seat, agent)),
            ),
            &SessionCommand::AddSeat { agent } => {
                done(self.hosting.hosting().and_then(|h| h.add_seat(agent)))
            }
            &SessionCommand::RemoveSeat(seat) => {
                done(self.hosting.hosting().and_then(|h| h.remove(seat)))
            }
            // The host's own seat is seat 0. Without a room, these fall to `joining` or are
            // refused.
            SessionCommand::Rename(name) if self.hosting.current.is_some() => {
                done(self.hosting.hosting().and_then(|h| h.rename(name)))
            }
            SessionCommand::PickDeck(deck) if self.hosting.current.is_some() => {
                done(self.hosting.hosting().and_then(|h| h.pick_deck(deck)))
            }
            SessionCommand::PickSupplement(supplement) if self.hosting.current.is_some() => {
                let supplement = supplement.as_ref();
                done((self.hosting.hosting()).and_then(|h| h.pick_supplement(supplement)))
            }
            SessionCommand::StartRoom => Some(Reply::Started(self.start_room())),
            SessionCommand::PlayAgain => done(self.hosting.hosting().and_then(Hosting::again)),
            &SessionCommand::LetAgentPlay(seat) => {
                done(self.hosting.hosting().and_then(|h| h.let_agent_play(seat)))
            }
            &SessionCommand::ReopenSeat(seat) => {
                done(self.hosting.hosting().and_then(|h| h.reopen(seat)))
            }
            _ => None,
        }
    }

    fn data(&self) -> Result<PathBuf, SessionError> {
        (self.recovery_data_dir().map(Path::to_owned)).ok_or(SessionError::NotHost)
    }

    /// Opens a room on the install's unified identity key, closing any room hosted before.
    fn open_room(&mut self, open: &OpenRoom) -> Result<(), SessionError> {
        let data = self.data()?;
        // Migrate any legacy `guest.key` to `identity.key` before opening the host endpoint.
        let _ = connect::identity_key_path(&data);
        let key_file = connect::IDENTITY_KEY_FILE.to_owned();
        let name = if open.name.trim().is_empty() {
            "Player"
        } else {
            open.name.trim()
        };
        let room = Room::open(
            self.modes,
            open.format.as_deref(),
            open.seats,
            open.options,
            &open.deck,
            name,
            key_file,
        )
        .map_err(|reason| SessionError::Deck {
            reason: vellum_messages::Msg::error_cause(reason),
        })?;
        self.host_room(room, &data)
    }

    /// Whether `SessionCommand::Resume` resumes the hosted room ([`newest_is_hosted`]).
    pub(crate) fn resumes_room(&self) -> bool {
        self.recovery_data_dir().is_some_and(newest_is_hosted)
    }

    /// Opens the room kept in `room.json` with its own key, so that its invite still works,
    /// and resumes its game. A room whose game had not started reopens in its lobby with the
    /// same seats, and the host's client shows its Room page. When the room is open already
    /// on its game, as after the game's engine panicked, it stays open, so that its guests
    /// stay connected, and only its game resumes.
    pub(crate) fn resume_room(&mut self) -> Result<(), SessionError> {
        let data = self.data()?;
        let mut room = Room::read(&data, self.modes)
            .filter(|room| !room.over)
            .ok_or(SessionError::Ended)?;
        let Some(save) = room.save.clone() else {
            room.starting = false;
            return self.host_room(room, &data);
        };
        let open = (self.hosting.current.as_ref()).is_some_and(|hosting| hosting.hosts_game(&save));
        if !open {
            // A guest that reconnects before the game resumes may not change the seats.
            room.starting = true;
            self.host_room(room, &data)?;
        }
        self.forget_quit();
        let resumed = self.sessions().resume_save(&save);
        if let Err(error) = resumed.and_then(|resumed| resumed.session.ok_or(SessionError::Ended)) {
            if !open {
                self.hosting.hosting()?.start_failed();
            }
            return Err(error);
        }
        self.give_cards();
        Ok(())
    }

    /// Hosts `room`, replacing any room hosted before. The reply does not wait on the network:
    /// the room is shown at once, and its thread opens the endpoint, which waits for a relay,
    /// while the previous room's endpoint closes on another thread.
    fn host_room(&mut self, room: Room, data: &Path) -> Result<(), SessionError> {
        self.hosting.end_later();
        let folder = data.join("multiplayer");
        std::fs::create_dir_all(&folder).map_err(|_| SessionError::Disconnected)?;
        let open = Arc::clone(
            self.hosting
                .open
                .as_ref()
                .ok_or(SessionError::Disconnected)?,
        );
        let key = folder.join(&room.key_file);
        let hosting = Hosting::open(
            room,
            Box::new(move || open(&key)),
            self.sessions(),
            self.inbox(),
            Some(data.to_owned()),
            self.hosting.timing,
            self.hosting.version.clone(),
        );
        *self
            .hosting
            .watch
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(hosting.shared());
        self.hosting.current = Some(hosting);
        // After the room is recorded, so that a sweep that starts now sees it.
        self.discovery.interrupt();
        Ok(())
    }

    /// Starts the hosted room's opening game once every guest is ready.
    fn start_room(&mut self) -> Result<(), SessionError> {
        let seed = (self.hosting.seed).unwrap_or_else(crate::session::clock_seed);
        let (opening, length, mode) = self.hosting.hosting()?.start(seed)?;
        self.forget_quit();
        let started = self.start_with_table(self.modes.table(&mode), |sessions| match length {
            MatchLength::One => sessions.start_game(&opening, None),
            MatchLength::BestOfThree => sessions.start_match(&opening).map(|(_, game)| game),
        });
        if let Err(error) = started {
            self.hosting.hosting()?.start_failed();
            return Err(error);
        }
        self.give_cards();
        Ok(())
    }
}
