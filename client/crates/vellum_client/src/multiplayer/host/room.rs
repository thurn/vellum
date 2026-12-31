//! The room a host keeps: who plays each seat, with which deck, whether each guest is ready
//! and connected, and whether the game has started. Nothing here sends or waits: `Hosting`
//! calls these under its lock and sends what they return.
//!
//! The room is also what `<data>/multiplayer/room.json` holds, so that a hosted game left
//! unfinished can be reopened with the same seats, the same guest keys and the same host key.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::session::ModeFactory;
use serde::{Deserialize, Serialize};
use vellum_module::SeatChoice;
use vellum_protocol::match_play::CardCounts;
use vellum_protocol::multiplayer::{Refusal, RoomState, RoomView, SeatPlayer, SeatView};
pub use vellum_protocol::{CONSTRUCTED_MODE as CONSTRUCTED, DANDAN_MODE as DANDAN};
use vellum_protocol::{DECKS, MatchLength, MatchOptions, SelectedMode, SessionId, SupplementLists};
use vellum_session::{RoomMode, Seat, StartGame};

fn module_version(mode: &RoomMode, modes: ModeFactory) -> Option<&'static str> {
    let id = mode.module_id()?;
    modes
        .module_versions
        .iter()
        .find_map(|&(module, version)| (module == id).then_some(version))
}

fn selection(format: &str) -> SelectedMode {
    SelectedMode {
        id: format.to_owned(),
        options: std::collections::BTreeMap::new(),
        module: None,
    }
}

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
    /// What the player brings in place of the Attraction deck and sticker sheets `deck` lists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supplement: Option<SupplementLists>,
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
    /// Stable mode ID, under the original room.json field name.
    pub format: String,
    #[serde(skip)]
    mode: Option<RoomMode>,
    #[serde(skip)]
    module_version: Option<&'static str>,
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
        modes: ModeFactory,
        format: Option<&str>,
        seats: u8,
        options: MatchOptions,
        deck: &str,
        name: &str,
        key_file: String,
    ) -> Result<Self, String> {
        // Older start screens omit the format for both Constructed and shared games.
        let format = match format {
            Some("sharedDeck") => DANDAN,
            Some(id) => id,
            None => DECKS
                .iter()
                .find(|choice| choice.key == deck && choice.shared)
                .map_or(CONSTRUCTED, |choice| choice.mode_id),
        };
        let mode = modes
            .room(&selection(format))
            .ok_or_else(|| format!("unknown mode {format:?}"))?;
        if !mode.offers(deck) {
            return Err(format!("{deck:?} is not a deck of {format}"));
        }
        check_options(&mode, format, usize::from(seats), options)?;
        let host = Place {
            player: Player::Host {
                name: name.to_owned(),
            },
            deck: Some(deck.to_owned()),
            supplement: None,
            ready: true,
            connected: true,
            handed: false,
        };
        let open = Place {
            player: Player::Open,
            deck: None,
            supplement: None,
            ready: false,
            connected: false,
            handed: false,
        };
        Ok(Self {
            format: format.to_owned(),
            module_version: module_version(&mode, modes),
            mode: Some(mode),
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

    /// Continue must recognize a hosted save even before the app resolves its mode.
    pub fn metadata(data: &Path) -> Option<Self> {
        let text = std::fs::read(Self::path(data)).ok()?;
        let mut room: Self = serde_json::from_slice(&text).ok()?;
        if room.updated.is_empty() {
            room.updated = super::super::modified(&Self::path(data));
        }
        Some(room)
    }

    /// Bind the saved keys to the installed mode before accepting guests.
    pub fn read(data: &Path, modes: ModeFactory) -> Option<Self> {
        let mut room = Self::metadata(data)?;
        if room.format == "sharedDeck" {
            DANDAN.clone_into(&mut room.format);
        }
        let mode = modes.room(&selection(&room.format))?;
        if !mode.format().seats().contains(room.seats.len())
            || room
                .seats
                .iter()
                .filter_map(|place| place.deck.as_deref())
                .any(|key| !mode.offers(key))
            || (room.seats.iter())
                .filter_map(|place| place.supplement.as_ref())
                .any(|lists| mode.check_supplement(&vellum_cards::CARDS, lists).is_err())
        {
            return None;
        }
        room.module_version = module_version(&mode, modes);
        room.mode = Some(mode);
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

    pub fn timed(&self) -> bool {
        self.options.match_length == MatchLength::BestOfThree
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
        let count = |list: &CardCounts| {
            (list.iter()).fold(0_u8, |sum, &(copies, _)| sum.saturating_add(copies))
        };
        // A player who has submitted nothing brings what their deck lists.
        let brought = |place: &Place| {
            let listed = || {
                let deck = place.deck.as_deref()?;
                Some(self.mode.as_ref()?.listed_supplement(deck))
            };
            (place.supplement.clone())
                .or_else(listed)
                .unwrap_or_default()
        };
        let seats = (self.seats.iter())
            .map(|place| (place, brought(place)))
            .map(|(place, brought)| SeatView {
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
                attractions: count(&brought.attractions),
                sticker_sheets: count(&brought.sticker_sheets),
            })
            .collect();
        RoomView {
            mode: Some(selection(&self.format)),
            options: self.options,
            format: String::new(),
            invite: String::new(),
            seats,
            you,
            state: self.state(),
            supplement: (self.seats.get(usize::from(you)))
                .and_then(|place| place.supplement.clone()),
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
    pub fn admit(
        &mut self,
        key: Key,
        name: &str,
        modules: &BTreeMap<String, String>,
        release: Option<&str>,
    ) -> Result<u8, Refusal> {
        if let Some(id) = self.mode.as_ref().and_then(RoomMode::module_id)
            && (self.module_version.is_none()
                || modules.get(id).map(String::as_str) != self.module_version)
        {
            return Err(Refusal::Mismatch {
                version: release.map(str::to_owned),
            });
        }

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
            supplement: None,
            ready: false,
            connected: true,
            handed: false,
        };
        Ok(u8::try_from(at).expect("a room has at most six seats"))
    }

    /// The player in `seat` (the host or a guest) picks `deck`. False when the deck does not suit the room's format,
    /// the game has started or the room has no deck choice (Dandân), and nothing changes.
    pub fn pick_deck(&mut self, seat: u8, deck: &str) -> bool {
        if !self.gathering()
            || self
                .mode
                .as_ref()
                .is_none_or(|mode| mode.shared() || !mode.offers(deck))
        {
            return false;
        }
        let Some(place) = self.seats.get_mut(usize::from(seat)) else {
            return false;
        };
        if !matches!(place.player, Player::Host { .. } | Player::Guest { .. }) {
            return false;
        }
        place.deck = Some(deck.to_owned());
        // What went with the deck before is no part of this one.
        place.supplement = None;
        // A guest says again that it is ready with its new deck. The host is always ready.
        place.ready = matches!(place.player, Player::Host { .. });
        true
    }

    /// The player in `seat` (the host or a guest) brings `supplement` in place of what their deck
    /// lists, or with `None` what it lists. False when the lists are not legal, the game has
    /// started or the room's deck is shared, and nothing changes.
    pub fn pick_supplement(&mut self, seat: u8, supplement: Option<&SupplementLists>) -> bool {
        if !self.gathering() {
            return false;
        }
        let Some(mode) = self.mode.as_ref().filter(|mode| !mode.shared()) else {
            return false;
        };
        if supplement
            .is_some_and(|lists| mode.check_supplement(&vellum_cards::CARDS, lists).is_err())
        {
            return false;
        }
        let Some(place) = self.seats.get_mut(usize::from(seat)) else {
            return false;
        };
        if !matches!(place.player, Player::Host { .. } | Player::Guest { .. }) {
            return false;
        }
        place.supplement = supplement.cloned();
        // As with a new deck, a guest says again that it is ready.
        place.ready = matches!(place.player, Player::Host { .. });
        true
    }

    /// The guest in `seat` says whether it is ready. A guest with no deck yet can't be,
    /// except in Dandân, where there is no deck to pick.
    pub fn ready(&mut self, seat: u8, ready: bool) -> bool {
        let Some(place) = self.seats.get(usize::from(seat)) else {
            return false;
        };
        let can = self.gathering()
            && matches!(place.player, Player::Guest { .. })
            && (!ready
                || self.mode.as_ref().is_some_and(|mode| match &place.deck {
                    Some(key) => !mode.shared() && mode.offers(key),
                    None => mode.shared(),
                }));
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
            supplement: None,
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
        if self.timed() {
            return 2..=2;
        }
        let range = self.mode.as_ref().expect("open room").format().seats();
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
            supplement: None,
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
        let mode = self.mode.as_ref()?;
        if !self.gathering() {
            return None;
        }
        check_options(mode, &self.format, self.seats.len(), self.options).ok()?;
        let choices = self
            .seats
            .iter()
            .enumerate()
            .map(|(at, place)| {
                let human = match place.player {
                    Player::Host { .. } if at == 0 => true,
                    Player::Guest { .. } if at != 0 && place.ready && place.connected => true,
                    Player::Open | Player::Agent if at != 0 => false,
                    _ => return None,
                };
                Some(SeatChoice {
                    seat: Seat::ALL[at],
                    human,
                    deck: place.deck.as_deref(),
                })
            })
            .collect::<Option<Vec<_>>>()?;
        let opening = mode
            .start(
                &vellum_cards::CARDS,
                &selection(&self.format),
                &choices,
                seed,
                vellum_search::CHAMPION,
                self.options.ante,
            )
            .and_then(|start| {
                let submitted: Vec<_> = (self.seats.iter())
                    .map(|place| place.supplement.clone())
                    .collect();
                start.bring(&vellum_cards::CARDS, &submitted)
            })
            .ok()?;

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
        Some((opening, self.options.match_length))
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
                    supplement: None,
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

fn check_options(
    mode: &RoomMode,
    format: &str,
    seats: usize,
    options: MatchOptions,
) -> Result<(), String> {
    if !mode.format().seats().contains(seats) {
        return Err(format!("{format} does not seat {seats} players"));
    }
    if options.match_length == MatchLength::BestOfThree && (format != CONSTRUCTED || seats != 2) {
        return Err("Best of three requires a two-player Constructed room".to_owned());
    }
    if options.ante && !mode.format().allows_ante() {
        return Err("a shared deck can't be played for ante".to_owned());
    }
    Ok(())
}

#[cfg(test)]
mod room_test;
