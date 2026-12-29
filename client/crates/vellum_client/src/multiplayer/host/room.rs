//! The room a host keeps: who plays each seat, with which deck, whether each guest is ready
//! and connected, and whether the game has started. Nothing here sends or waits: `Hosting`
//! calls these under its lock and sends what they return.
//!
//! The room is also what `<data>/multiplayer/room.json` holds, so that a hosted game left
//! unfinished can be reopened with the same seats, the same guest keys and the same host key.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use vellum_protocol::multiplayer::{Refusal, RoomState, RoomView, SeatPlayer, SeatView};
use vellum_protocol::{
    COMMANDER_FORMAT, DECKS, DeckChoice, MatchLength, MatchOptions, RANDOM_DECK, SessionId,
};
use vellum_session::{Format, Seat, StartGame};

/// `RoomView::format` of a game of constructed decklists.
pub const CONSTRUCTED: &str = "constructed";
/// `RoomView::format` of a Dandân game, in which both players draw from one library.
pub const DANDAN: &str = "dandan";

/// The longest name a guest's seat shows, in characters. A longer one is cut.
const NAME_CHARS: usize = 32;

/// Who plays a seat, as the host records it: a guest by the endpoint key its transport
/// authenticated.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Player {
    Host {
        name: String,
    },
    Guest {
        name: String,
        key: Key,
    },
    Open,
    Agent,
    /// A guest's seat, opened during the game after that guest's device was lost: the next
    /// guest with a key the room does not know takes it and keeps the name.
    Reserved {
        name: String,
    },
}

/// A guest's endpoint key, written in `room.json` as 64 hexadecimal digits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Key(pub [u8; 32]);

impl Serialize for Key {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let hex = self.0.iter().fold(String::new(), |mut hex, byte| {
            hex.push(char::from_digit(u32::from(byte >> 4), 16).unwrap_or('0'));
            hex.push(char::from_digit(u32::from(byte & 15), 16).unwrap_or('0'));
            hex
        });
        serializer.serialize_str(&hex)
    }
}

impl<'de> Deserialize<'de> for Key {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let hex = String::deserialize(deserializer)?;
        let mut key = [0; 32];
        let digits = hex.as_bytes();
        if digits.len() != 64 {
            return Err(serde::de::Error::custom("a key has 64 hexadecimal digits"));
        }
        for (at, byte) in key.iter_mut().enumerate() {
            let pair = std::str::from_utf8(&digits[2 * at..2 * at + 2]).unwrap_or("");
            *byte = u8::from_str_radix(pair, 16)
                .map_err(|_| serde::de::Error::custom("a key has 64 hexadecimal digits"))?;
        }
        Ok(Self(key))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Place {
    pub player: Player,
    pub deck: Option<String>,
    #[serde(skip)]
    pub ready: bool,
    /// Whether a guest's link is up. The host and an agent always count as connected.
    #[serde(skip)]
    pub connected: bool,
    /// Whether the host has handed this guest's seat to the AI during the game, so that the
    /// guest takes it back when it reconnects.
    #[serde(skip)]
    pub handed: bool,
}

/// What [`Room::remove_seat`] did: the key of the guest it removed, if one sat there, and
/// whether the seat is gone or only open again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Removal {
    pub guest: Option<Key>,
    pub gone: bool,
}

/// The room, and what `room.json` keeps of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Room {
    /// [`CONSTRUCTED`], [`COMMANDER_FORMAT`] or [`DANDAN`].
    pub format: String,
    /// The options both players see before readying, fixed for the life of the room.
    #[serde(default, skip_serializing_if = "MatchOptions::is_default")]
    options: MatchOptions,
    /// Every seat, the host's first.
    pub seats: Vec<Place>,
    /// The file in `<data>/multiplayer/` that holds the host's endpoint key for this room.
    pub key_file: String,
    /// The stem of the replay file of the room's game, once one has started.
    pub save: Option<String>,
    /// Whether the room's game ended, so that there is nothing to resume.
    #[serde(default)]
    pub over: bool,
    /// When `room.json` was last written, in UTC RFC 3339 (`vellum_session::journal::utc`),
    /// which Continue compares with the other games the player left. A file from before it was
    /// kept reads as the file's modification time.
    #[serde(default)]
    pub updated: String,
    #[serde(skip)]
    pub session: Option<SessionId>,
    /// Whether the game is being started or resumed: `Hosting::start` or a resumed room has
    /// returned and the worker has yet to announce its game. Guests see the room as gathering, but
    /// nothing about its seats may change, because the game is dealt from them.
    #[serde(skip)]
    pub starting: bool,
    /// The seats that `start` turned from open to the AI's, so that a failed start can open
    /// them again.
    #[serde(skip)]
    pub converted: Vec<u8>,
}

impl Room {
    /// A room of `seats` seats for `format` (a `StartRequest::format`) and the host's `deck`,
    /// whose key is in `key_file`. The deck may be `RANDOM_DECK`, the Start screen's default,
    /// which `start` turns into one of the format's decks from the game's seed.
    ///
    /// # Errors
    ///
    /// When the deck, the seat count or the match options do not suit the format.
    pub fn open(
        format: Option<&str>,
        seats: u8,
        options: MatchOptions,
        deck: &str,
        name: &str,
        key_file: String,
    ) -> Result<Self, String> {
        let shared = if deck == RANDOM_DECK {
            false
        } else {
            (DECKS.iter())
                .find(|choice| choice.key == deck)
                .ok_or_else(|| format!("no deck is called {deck:?}"))?
                .shared
        };
        let format = match (format, shared) {
            (Some(COMMANDER_FORMAT), _) => COMMANDER_FORMAT,
            (None, true) => DANDAN,
            (None, false) => CONSTRUCTED,
            (Some(other), _) => return Err(format!("no format is called {other:?}")),
        };
        if !deck_suits(format, deck) {
            return Err(format!("{deck:?} is not a deck of {format}"));
        }
        if !engine_format(format).seats().contains(usize::from(seats)) {
            return Err(format!("{format} does not seat {seats} players"));
        }
        check_options(format, usize::from(seats), options)?;
        let host = Place {
            player: Player::Host {
                name: name.to_owned(),
            },
            deck: Some(deck.to_owned()),
            ready: true,
            connected: true,
            handed: false,
        };
        let open = Place {
            player: Player::Open,
            deck: None,
            ready: false,
            connected: false,
            handed: false,
        };
        Ok(Self {
            format: format.to_owned(),
            options,
            seats: std::iter::once(host)
                .chain(std::iter::repeat_n(open, usize::from(seats) - 1))
                .collect(),
            key_file,
            save: None,
            over: false,
            updated: String::new(),
            session: None,
            starting: false,
            converted: Vec::new(),
        })
    }

    /// `<data>/multiplayer/room.json`.
    pub fn path(data: &Path) -> PathBuf {
        data.join("multiplayer").join("room.json")
    }

    /// The room kept in `data`, if one is and it can be read, with every guest disconnected
    /// and no one ready.
    pub fn read(data: &Path) -> Option<Self> {
        let text = std::fs::read(Self::path(data)).ok()?;
        let mut room: Self = serde_json::from_slice(&text).ok()?;
        if room.updated.is_empty() {
            room.updated = super::super::modified(&Self::path(data));
        }
        for place in &mut room.seats {
            place.connected = matches!(place.player, Player::Host { .. } | Player::Agent);
            place.ready = matches!(place.player, Player::Host { .. });
        }
        Some(room)
    }

    /// Writes the room to `room.json` in `data`, stamped with the time now (`updated`),
    /// through a partial file so that a crash leaves the previous one.
    pub fn write(&self, data: &Path) -> std::io::Result<()> {
        let path = Self::path(data);
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let partial = path.with_extension("json.partial");
        let kept = Self {
            updated: vellum_session::journal::utc(std::time::SystemTime::now()),
            ..self.clone()
        };
        std::fs::write(&partial, serde_json::to_vec_pretty(&kept)?)?;
        std::fs::rename(partial, path)
    }

    pub fn state(&self) -> RoomState {
        match self.session {
            _ if self.over => RoomState::Over,
            Some(session) => RoomState::Playing { session },
            None => RoomState::Gathering,
        }
    }

    /// Whether the seats may still change: no game is playing, over or being started.
    pub fn gathering(&self) -> bool {
        self.state() == RoomState::Gathering && !self.starting
    }

    /// The room as the player in seat `you` sees it, with no invite: `Hosting` fills it in.
    pub fn view(&self, you: u8) -> RoomView {
        let seats = (self.seats.iter())
            .map(|place| SeatView {
                player: match &place.player {
                    Player::Host { name } => SeatPlayer::Host { name: name.clone() },
                    // Other guests see a reserved seat as its guest, who is not connected.
                    Player::Guest { name, .. } | Player::Reserved { name } => {
                        SeatPlayer::Guest { name: name.clone() }
                    }
                    Player::Open => SeatPlayer::Open,
                    Player::Agent => SeatPlayer::Agent,
                },
                deck: place.deck.clone(),
                ready: place.ready,
                connected: place.connected,
            })
            .collect();
        RoomView {
            mode: None,
            options: self.options,
            format: self.format.clone(),
            invite: String::new(),
            seats,
            you,
            state: self.state(),
        }
    }

    /// The seat the guest with `key` holds, if any.
    pub fn seat_of(&self, key: Key) -> Option<u8> {
        let at = (self.seats.iter())
            .position(|place| matches!(&place.player, Player::Guest { key: k, .. } if *k == key))?;
        u8::try_from(at).ok()
    }

    /// Seats the guest with `key` and `name`: in the seat its key already holds, or before
    /// the start in the lowest open seat. Returns the seat, or why the guest is refused.
    pub fn admit(&mut self, key: Key, name: &str) -> Result<u8, Refusal> {
        if let Some(seat) = self.seat_of(key) {
            self.seats[usize::from(seat)].connected = true;
            return Ok(seat);
        }
        if let RoomState::Playing { .. } = self.state()
            && !self.starting
            && let Some(at) = (self.seats.iter())
                .position(|place| matches!(place.player, Player::Reserved { .. }))
        {
            // A guest on a new device takes a seat the host reopened during the game.
            let Player::Reserved { name: kept } = &self.seats[at].player else {
                return Err(Refusal::Started);
            };
            self.seats[at].player = Player::Guest {
                name: kept.clone(),
                key,
            };
            self.seats[at].connected = true;
            return Ok(u8::try_from(at).expect("a room has at most six seats"));
        }
        if !self.gathering() {
            return Err(Refusal::Started);
        }
        let at = (self.seats.iter())
            .position(|place| place.player == Player::Open)
            .ok_or(Refusal::Full)?;
        let name: String = name.trim().chars().take(NAME_CHARS).collect();
        self.seats[at] = Place {
            player: Player::Guest { name, key },
            deck: None,
            ready: false,
            connected: true,
            handed: false,
        };
        Ok(u8::try_from(at).expect("a room has at most six seats"))
    }

    /// The player in `seat` (the host or a guest) picks `deck`. False when the deck does not suit the room's format,
    /// the game has started or the room has no deck choice (Dandân), and nothing changes.
    pub fn pick_deck(&mut self, seat: u8, deck: &str) -> bool {
        if !self.gathering() || self.format == DANDAN || !deck_suits(&self.format, deck) {
            return false;
        }
        let Some(place) = self.seats.get_mut(usize::from(seat)) else {
            return false;
        };
        place.deck = Some(deck.to_owned());
        // A guest says again that it is ready with its new deck. The host is always ready.
        place.ready = matches!(place.player, Player::Host { .. });
        true
    }

    /// The guest in `seat` says whether it is ready. A guest with no deck yet can't be,
    /// except in Dandân, where there is no deck to pick.
    pub fn ready(&mut self, seat: u8, ready: bool) -> bool {
        let Some(place) = self.seats.get(usize::from(seat)) else {
            return false;
        };
        let can = self.gathering() && (!ready || self.format == DANDAN || place.deck.is_some());
        if can {
            self.seats[usize::from(seat)].ready = ready;
        }
        can
    }

    /// Before the start, the guest in `seat` leaves, or the host removes it, and the seat is
    /// open again.
    pub fn vacate(&mut self, seat: u8) -> bool {
        let gathering = self.gathering();
        let Some(place) = self.seats.get_mut(usize::from(seat)) else {
            return false;
        };
        if !gathering || !matches!(place.player, Player::Guest { .. }) {
            return false;
        }
        *place = Place {
            player: Player::Open,
            deck: None,
            ready: false,
            connected: false,
            handed: false,
        };
        true
    }

    /// During the game, the host opens the seat of the disconnected guest in `seat` for a guest
    /// on another device. Returns the old guest's key, which the room must refuse from then on,
    /// as `Reopened::Freed`, or `None` when the seat is not a disconnected guest's. A seat
    /// already reserved stays so (`Reopened::Already`).
    pub fn reopen(&mut self, seat: u8) -> Option<Reopened> {
        let playing = matches!(self.state(), RoomState::Playing { .. }) && !self.starting;
        let place = self.seats.get_mut(usize::from(seat))?;
        match &place.player {
            Player::Reserved { .. } if playing => Some(Reopened::Already),
            Player::Guest { name, key } if playing && !place.connected => {
                let (name, key) = (name.clone(), *key);
                place.player = Player::Reserved { name };
                Some(Reopened::Freed(key))
            }
            _ => None,
        }
    }

    /// Before the start, the host switches the open seat `seat` to the AI, or the AI's seat
    /// back to open.
    pub fn set_agent(&mut self, seat: u8, agent: bool) -> bool {
        if !self.gathering() {
            return false;
        }
        let Some(place) = self.seats.get_mut(usize::from(seat)) else {
            return false;
        };
        let (from, to) = if agent {
            (Player::Open, Player::Agent)
        } else {
            (Player::Agent, Player::Open)
        };
        if place.player != from {
            return false;
        }
        place.player = to;
        place.connected = agent;
        place.deck = None;
        true
    }

    /// The fewest and most seats the room's format seats.
    fn seat_range(&self) -> std::ops::RangeInclusive<usize> {
        if self.options.match_length == MatchLength::BestOfThree {
            return 2..=2;
        }
        let range = engine_format(&self.format).seats();
        usize::from(range.min)..=usize::from(range.max)
    }

    /// Before the start, the host adds a seat: an open one, or one the AI plays (`agent`).
    /// Adding the AI fills the first open seat instead when there is one, so that a room at
    /// its most seats can still have the AI play its open seat. False when the room may not
    /// grow and, for the AI, has no open seat.
    pub fn add_seat(&mut self, agent: bool) -> bool {
        if !self.gathering() {
            return false;
        }
        if agent
            && let Some(open) = (self.seats.iter()).position(|place| place.player == Player::Open)
        {
            let seat = u8::try_from(open).expect("a room has at most six seats");
            return self.set_agent(seat, true);
        }
        if self.seats.len() >= *self.seat_range().end() {
            return false;
        }
        self.seats.push(Place {
            player: if agent { Player::Agent } else { Player::Open },
            deck: None,
            ready: false,
            connected: agent,
            handed: false,
        });
        true
    }

    /// Before the start, the host removes the seat `seat`, and the seats after it move up one.
    /// A room at its fewest seats keeps the seat, open again, and an open seat there stays.
    /// Returns what happened to the seat, or `None` when nothing changed.
    pub fn remove_seat(&mut self, seat: u8) -> Option<Removal> {
        let at = usize::from(seat);
        let place = self.seats.get(at)?;
        if !self.gathering() || matches!(place.player, Player::Host { .. }) {
            return None;
        }
        let guest = match &place.player {
            Player::Guest { key, .. } => Some(*key),
            // A reserved seat exists only during a game, when no seat is removed.
            Player::Host { .. } | Player::Open | Player::Agent | Player::Reserved { .. } => None,
        };
        if self.seats.len() > *self.seat_range().start() {
            self.seats.remove(at);
            return Some(Removal { guest, gone: true });
        }
        let cleared = match place.player {
            Player::Guest { .. } => self.vacate(seat),
            Player::Agent => self.set_agent(seat, false),
            Player::Host { .. } | Player::Open | Player::Reserved { .. } => false,
        };
        cleared.then_some(Removal { guest, gone: false })
    }

    /// Before the start, the player in `seat` (the host or a guest) is called `name` from now
    /// on, cut to the longest name a seat shows. False for an open or AI seat.
    pub fn rename(&mut self, seat: u8, name: &str) -> bool {
        let gathering = self.gathering();
        let Some(place) = self.seats.get_mut(usize::from(seat)) else {
            return false;
        };
        let cut: String = name.trim().chars().take(NAME_CHARS).collect();
        match &mut place.player {
            Player::Host { name } | Player::Guest { name, .. } if gathering => {
                *name = cut;
                true
            }
            _ => false,
        }
    }

    /// The game to start: every guest is ready, open seats become the AI's, which play the
    /// host's deck (or the next Commander deck), and the humans are the host's seat followed
    /// by the guests'. Returns the opening deal and the room's match length. A guest who
    /// is away or unready, or an incompatible saved room, prevents the start.
    pub fn start(&mut self, seed: u64) -> Option<(StartGame, MatchLength)> {
        if !self.gathering() || check_options(&self.format, self.seats.len(), self.options).is_err()
        {
            return None;
        }
        let guests_ready = (self.seats.iter())
            .filter(|place| matches!(place.player, Player::Guest { .. }))
            .all(|place| place.ready && place.connected);
        if !guests_ready {
            return None;
        }
        self.converted.clear();
        for (at, place) in self.seats.iter_mut().enumerate() {
            if place.player == Player::Open {
                place.player = Player::Agent;
                place.connected = true;
                self.converted
                    .push(u8::try_from(at).expect("a room has at most six seats"));
            }
        }
        self.starting = true;
        let humans: Vec<Seat> = (self.seats.iter().enumerate())
            .filter(|(_, place)| matches!(place.player, Player::Host { .. } | Player::Guest { .. }))
            .map(|(at, _)| Seat::ALL[at])
            .collect();
        let count = u8::try_from(self.seats.len()).expect("a room has at most six seats");
        let agents = StartGame::others(count, &humans, vellum_search::CHAMPION);
        let host_deck = self.seats[0].deck.clone().unwrap_or_default();
        let Some((decks, sideboards)) = self.decklists(&host_deck, seed) else {
            self.unstart();
            return None;
        };
        let opening = StartGame {
            seed,
            format: engine_format(&self.format),
            decks,
            humans,
            agents,
            stops: vellum_protocol::StopsSetting::SMART,
            sideboards,
            ante: self.options.ante,
        };
        Some((opening, self.options.match_length))
    }

    /// Each seat's decklist and sideboard. A seat with no deck plays the host's, or in
    /// Commander the next Commander deck after the host's, so that no two commanders repeat
    /// while there are others. A seat whose deck is `RANDOM_DECK` plays one picked from `seed`.
    fn decklists(&self, host: &str, seed: u64) -> Option<(Lists, Lists)> {
        let host = dealt(&self.format, host, seed);
        let owned = |list: &[(u8, &str)]| -> Vec<(u8, String)> {
            list.iter()
                .map(|&(count, name)| (count, name.to_owned()))
                .collect()
        };
        if self.format == DANDAN {
            let deck = vellum_cards::decks::named(host)?;
            let sideboard = owned(deck.sideboard);
            return Some((
                vec![owned(deck.list), Vec::new()],
                vec![sideboard.clone(), sideboard],
            ));
        }
        let commanders: Vec<&str> = (DECKS.iter())
            .filter(|choice| choice.format == Some(COMMANDER_FORMAT))
            .map(|choice| choice.key)
            .collect();
        let mut spare = commanders
            .iter()
            .cycle()
            .skip_while(|&&key| key != host)
            .skip(1);
        let (mut decks, mut sideboards) = (Vec::new(), Vec::new());
        for (at, place) in self.seats.iter().enumerate() {
            let key = match (at, &place.deck, self.format.as_str()) {
                (0, _, _) => host,
                (_, Some(key), _) => dealt(&self.format, key, seat_seed(seed, at)),
                (_, None, COMMANDER_FORMAT) => spare.next().copied().unwrap_or(host),
                (_, None, _) => host,
            };
            let deck = vellum_cards::decks::named(key)?;
            decks.push(owned(deck.list));
            // A Commander game's sideboard is its commanders alone (`start_commander`).
            let commander = self.format == COMMANDER_FORMAT && !deck.commanders.is_empty();
            sideboards.push(if commander {
                (deck.commanders.iter())
                    .map(|&name| (1, name.to_owned()))
                    .collect()
            } else {
                owned(deck.sideboard)
            });
        }
        Some((decks, sideboards))
    }

    /// The game did not start: the room gathers again, and the seats that `start` gave to the
    /// AI are open again.
    pub fn unstart(&mut self) {
        for at in std::mem::take(&mut self.converted) {
            if let Some(place) = self.seats.get_mut(usize::from(at))
                && place.player == Player::Agent
            {
                place.player = Player::Open;
                place.connected = false;
            }
        }
        self.starting = false;
    }

    /// The game started or resumed: the room's seats are settled. A resumed game replays the
    /// host's Let AI play from its save, which `handed` is not kept in, so a guest away at the
    /// resume may find its seat the AI's: it takes the seat back when it reconnects, which
    /// changes nothing where the AI never had it.
    pub fn begun(&mut self) {
        self.starting = false;
        self.converted.clear();
        for place in &mut self.seats {
            place.handed |= matches!(place.player, Player::Guest { .. }) && !place.connected;
        }
    }

    /// The room's game ended: the room is over until the host plays again.
    pub fn finish(&mut self) {
        self.over = true;
        for place in &mut self.seats {
            place.handed = false;
        }
    }

    /// Back to gathering with the same seats and decks, and every guest's Ready cleared.
    pub fn again(&mut self) -> bool {
        if !self.over {
            return false;
        }
        self.over = false;
        self.session = None;
        self.save = None;
        for place in &mut self.seats {
            if matches!(place.player, Player::Reserved { .. }) {
                // A seat nobody took before the game ended is open to anyone again.
                *place = Place {
                    player: Player::Open,
                    deck: None,
                    ready: false,
                    connected: false,
                    handed: false,
                };
            }
            if matches!(place.player, Player::Guest { .. }) {
                place.ready = false;
            }
        }
        true
    }
}

/// What `Room::reopen` did.
pub(crate) enum Reopened {
    /// The guest's seat is reserved now, and the guest's key must be refused from here on.
    Freed(Key),
    /// The seat was reserved already.
    Already,
}

/// A decklist or sideboard for each seat: (count, card name).
type Lists = Vec<Vec<(u8, String)>>;

/// The engine's format of the room's `format`.
fn engine_format(format: &str) -> Format {
    match format {
        COMMANDER_FORMAT => Format::COMMANDER,
        DANDAN => Format::SHARED_DECK,
        _ => Format::CONSTRUCTED,
    }
}

fn check_options(format: &str, seats: usize, options: MatchOptions) -> Result<(), String> {
    if options.match_length == MatchLength::BestOfThree && (format != CONSTRUCTED || seats != 2) {
        return Err("Best of three requires a two-player Constructed room".to_owned());
    }
    if options.ante && format == DANDAN {
        return Err("a shared deck can't be played for ante".to_owned());
    }
    Ok(())
}

/// Whether `deck` is a deck of `DECKS` that plays in `format`, or `RANDOM_DECK` in a format
/// with a choice of decks.
fn deck_suits(format: &str, deck: &str) -> bool {
    (deck == RANDOM_DECK && format != DANDAN)
        || (DECKS.iter()).any(|choice| choice.key == deck && plays_in(format, choice))
}

/// Whether the deck `choice` plays in `format`.
fn plays_in(format: &str, choice: &DeckChoice) -> bool {
    match format {
        COMMANDER_FORMAT => choice.format == Some(COMMANDER_FORMAT),
        DANDAN => choice.shared,
        _ => !choice.shared && choice.format.is_none(),
    }
}

/// The deck `key` names in a game of `format` dealt from `seed`: `key` itself, or for
/// `RANDOM_DECK` one of the format's decks, picked from `seed`.
fn dealt<'a>(format: &str, key: &'a str, seed: u64) -> &'a str {
    if key != RANDOM_DECK {
        return key;
    }
    let choices: Vec<&'static str> = (DECKS.iter())
        .filter(|choice| plays_in(format, choice))
        .map(|choice| choice.key)
        .collect();
    // A SplitMix64 step, so that neighbouring seeds pick unrelated decks.
    let mut mixed = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    mixed ^= mixed >> 31;
    let len = u64::try_from(choices.len()).unwrap_or(u64::MAX).max(1);
    let at = usize::try_from(mixed % len).unwrap_or_default();
    choices.get(at).copied().unwrap_or(key)
}

/// The seed that picks seat `at`'s random deck, so that two seats that both chose a random
/// deck need not get the same one.
fn seat_seed(seed: u64, at: usize) -> u64 {
    seed.wrapping_add(
        u64::try_from(at)
            .unwrap_or_default()
            .wrapping_mul(0xD1B5_4A32_D192_ED03),
    )
}

#[cfg(test)]
mod room_test;
