//! Resolve a mode's choices once, before a game takes over the session. Only the resulting
//! lists go to the engine. Replaying them never calls the mode.

use std::collections::BTreeMap;

use vellum_card_names::decks;
use vellum_engine::CardTable;
use vellum_messages::Msg;
use vellum_module::{
    AssignedDeck, Assignment, BuiltList, CardFacts, CardRecord, DeckList, DeckRole, Mode, Play,
    SeatChoice, SetupInput, SplitMix64,
};
use vellum_protocol::{DECKS, SelectedMode};

use crate::{Format, MatchState, ReplayFile, Seat, SessionError, StartGame, StartRequest};

mod room;
pub use room::RoomMode;

struct Facts;

impl CardFacts for Facts {
    fn card(&self, name: &str) -> Option<CardRecord> {
        vellum_card_store::STORE.card(name)
    }
}

fn invalid(reason: impl Into<String>) -> SessionError {
    SessionError::Deck {
        reason: Msg::error_cause(reason.into()),
    }
}

fn check_seats(format: Format, count: usize) -> Result<(), SessionError> {
    if !format.seats().contains(count) {
        return Err(invalid(format!(
            "this format does not seat {count} players"
        )));
    }
    Ok(())
}

fn offered(mode: &Mode, key: &str) -> Result<&'static [DeckList<'static>], SessionError> {
    mode.deck(key)
        .map(|deck| deck.lists)
        .ok_or_else(|| invalid(format!("unknown deck {key:?} for {}", mode.id.as_str())))
}

fn owned(cards: &[(u8, &str)]) -> Vec<(u8, String)> {
    cards
        .iter()
        .map(|&(n, name)| (n, name.to_owned()))
        .collect()
}

/// A missing pick plays the host's deck unless the mode assigns it another one.
fn default_picks(input: SetupInput<'_>, shared: bool) -> Result<Vec<Assignment>, SessionError> {
    let host = input.seats[0].deck;
    let count = if shared { 1 } else { input.seats.len() };
    input.seats[..count]
        .iter()
        .map(|choice| {
            let key = choice
                .deck
                .or(host)
                .ok_or_else(|| invalid("missing deck choice"))?;
            Ok(Assignment {
                seat: choice.seat,
                deck: AssignedDeck::Offered(key.to_owned()),
            })
        })
        .collect()
}

impl MatchState {
    /// The resolved opening deal, or a fresh deal using the two locked splits.
    pub(crate) fn game_start(&self) -> StartGame {
        let mut start = self.opening.clone();
        if self.game_number > 1 {
            start.seed = self.game_seed();
            start.decks = self
                .committed
                .iter()
                .map(|split| split.main.clone())
                .collect();
            start.sideboards = self
                .committed
                .iter()
                .map(|split| split.sideboard.clone())
                .collect();
        }
        start
    }
}

impl StartGame {
    /// Resolve a solo request with the selected descriptor. Older requests still name
    /// the mode through the historical format field.
    pub fn from_mode_request(
        cards: &'static CardTable,
        mode: &Mode,
        request: &StartRequest,
    ) -> Result<Self, SessionError> {
        Self::assigned_request(cards, mode, request, |start, _, _| start.checked(cards))
    }

    // Sessions::start_mode deals the game itself before retiring the previous one.
    pub(super) fn assigned_request<T>(
        cards: &'static CardTable,
        mode: &Mode,
        request: &StartRequest,
        finish: impl FnOnce(Self, SetupInput<'_>, &SelectedMode) -> Result<T, SessionError>,
    ) -> Result<T, SessionError> {
        let requested = request
            .requested_mode_id()
            .map_err(|error| invalid(error.to_string()))?;
        let id = match requested {
            Some(id) => id,
            None if mode.format.decks().contains(&DeckRole::SharedLibrary) => {
                // Older requests implicitly selected the shared mode by deck key.
                mode.id.as_str()
            }
            None => return Err(invalid("missing mode selection")),
        };
        let selected = request.mode.clone().unwrap_or_else(|| SelectedMode {
            id: id.to_owned(),
            options: BTreeMap::new(),
            module: None,
        });
        let count = 1 + usize::from(request.opponents.unwrap_or(1));
        check_seats(mode.format, count)?;
        let seats: Vec<_> = Seat::ALL[..count]
            .iter()
            .map(|&seat| {
                let human = seat == Seat::P0;
                SeatChoice {
                    seat,
                    human,
                    deck: if human {
                        Some(request.deck.as_str())
                    } else if request.mode.is_none() {
                        None
                    } else {
                        request.opponent_deck.as_deref()
                    },
                }
            })
            .collect();
        let seed = request
            .seed
            .map_or_else(super::control::clock_seed, u64::from);
        with_input(mode, &selected, Play::Solo, &seats, seed, |input| {
            let start = Self::assign_mode(cards, mode, input, &crate::ai::opponent(request))?;
            finish(for_ante(start, request.ante)?, input, &selected)
        })
    }

    /// Resolve an already selected mode for a room or solo table. Pass the seats in table
    /// order, including those with no pick. The callback may return assignments in any order.
    /// A shared library belongs in the first slot only.
    pub fn resolve_mode(
        cards: &'static CardTable,
        mode: &Mode,
        selected: &SelectedMode,
        play: Play,
        seats: &[SeatChoice<'_>],
        seed: u64,
        agent: &str,
    ) -> Result<Self, SessionError> {
        with_input(mode, selected, play, seats, seed, |input| {
            Self::assign_mode(cards, mode, input, agent)?.checked(cards)
        })
    }

    // A caller inspecting a request without launching it still needs the kernel's full
    // fit checks, including the slots occupied by commanders and cards created in play.
    fn checked(self, cards: &'static CardTable) -> Result<Self, SessionError> {
        ReplayFile::dealt(&self).setup(cards)?;
        Ok(self)
    }

    fn assign_mode(
        cards: &'static CardTable,
        mode: &Mode,
        input: SetupInput<'_>,
        agent: &str,
    ) -> Result<Self, SessionError> {
        let SetupInput { seats, seed, .. } = input;
        let shared = mode.format.decks().contains(&DeckRole::SharedLibrary);
        let assigned = match mode.assign {
            Some(assign) => {
                assign(input, &Facts).map_err(|reason| SessionError::Deck { reason })?
            }
            None => default_picks(input, shared)?,
        };
        let count = if shared { 1 } else { seats.len() };
        let mut by_seat = vec![None; count];
        for Assignment { seat, deck } in assigned {
            let Some(slot @ None) = by_seat.get_mut(seat.index()) else {
                return Err(invalid(format!(
                    "unexpected or repeated assignment for {seat:?}"
                )));
            };
            let lists = match deck {
                AssignedDeck::Offered(key) => offered(mode, &key)?
                    .iter()
                    .map(|list| BuiltList {
                        role: list.role,
                        cards: owned(list.cards),
                    })
                    .collect(),
                AssignedDeck::Built(lists) => lists,
            };
            check_lists(cards, mode, &lists)?;
            *slot = Some(lists);
        }
        let humans = seats
            .iter()
            .filter(|choice| choice.human)
            .map(|choice| choice.seat)
            .collect();
        let mut start = Self::table(mode.format, seed, seats.len(), humans, agent);
        for (index, lists) in by_seat.into_iter().enumerate() {
            let lists = lists.ok_or_else(|| invalid(format!("no assignment for seat {index}")))?;
            for list in lists {
                match list.role {
                    DeckRole::Library | DeckRole::SharedLibrary => start.decks[index] = list.cards,
                    DeckRole::Commander | DeckRole::Companion | DeckRole::Sideboard => {
                        start.sideboards[index].extend(list.cards);
                    }
                }
            }
        }
        Ok(start)
    }
}

fn with_input<T>(
    mode: &Mode,
    selected: &SelectedMode,
    play: Play,
    seats: &[SeatChoice<'_>],
    seed: u64,
    finish: impl FnOnce(SetupInput<'_>) -> Result<T, SessionError>,
) -> Result<T, SessionError> {
    if selected.id != mode.id.as_str() {
        return Err(invalid(format!("unavailable mode {:?}", selected.id)));
    }
    check_seats(mode.format, seats.len())?;
    for (index, choice) in seats.iter().enumerate() {
        if choice.seat.index() != index {
            return Err(invalid("expected one choice per seat in table order"));
        }
        if let Some(key) = choice.deck {
            offered(mode, key)?;
        }
    }
    let options: Vec<_> = selected
        .options
        .iter()
        .map(|(key, value)| (key.as_str(), value.as_str()))
        .collect();
    let input = SetupInput {
        seed,
        play,
        options: &options,
        seats,
        decks: mode.decks,
    };
    finish(input)
}

/// Sideboards and companions can be absent. Other roles must occur once, in format order.
/// Check the boundary between commanders and a companion before flattening the two lists.
fn check_lists(
    cards: &'static CardTable,
    mode: &Mode,
    lists: &[BuiltList],
) -> Result<(), SessionError> {
    let mut remaining = lists;
    for &role in mode.format.decks() {
        let Some((list, rest)) = remaining
            .split_first()
            .filter(|(list, _)| list.role == role)
        else {
            if matches!(role, DeckRole::Sideboard | DeckRole::Companion) {
                continue;
            }
            return Err(invalid(format!("expected a {role:?} list")));
        };
        remaining = rest;
        let mut size = 0;
        for (index, (n, name)) in list.cards.iter().enumerate() {
            if *n == 0 {
                return Err(invalid(format!("zero copies of {name}")));
            }
            let def = cards
                .get(name)
                .ok_or_else(|| SessionError::UnknownCard { name: name.clone() })?;
            let companion = || {
                def.front()
                    .abilities
                    .iter()
                    .any(vellum_card::Ability::is_companion)
            };
            if (role == DeckRole::Companion && !companion())
                || (role == DeckRole::Commander && index > 0 && companion())
            {
                return Err(invalid(format!("{name} cannot occupy that {role:?} slot")));
            }
            size += usize::from(*n);
        }
        match role {
            DeckRole::Library | DeckRole::SharedLibrary
                if size < mode.format.minimum_deck().unwrap_or(1) =>
            {
                return Err(invalid(format!("too few cards in the library ({size})")));
            }
            DeckRole::Commander if size == 0 => return Err(invalid("missing commander")),
            _ => (),
        }
    }
    if !remaining.is_empty() {
        return Err(invalid(format!("unexpected {:?} list", remaining[0].role)));
    }
    if let Some(validate) = mode.validate {
        let borrowed: Vec<Vec<_>> = lists
            .iter()
            .map(|list| {
                list.cards
                    .iter()
                    .map(|(n, name)| (*n, name.as_str()))
                    .collect()
            })
            .collect();
        let views: Vec<_> = lists
            .iter()
            .zip(&borrowed)
            .map(|(list, cards)| DeckList {
                role: list.role,
                cards,
            })
            .collect();
        if let Some(reason) = validate(&views, &Facts).into_iter().next() {
            return Err(SessionError::Deck { reason });
        }
    }
    Ok(())
}

/// The game the UI's request starts: the decks it names against the agent it names, in each
/// of the opponents' seats, the human in seat 0 under the smart stops.
///
/// A standalone legacy Commander request seats the human with their selected deck and uses
/// the other test decks for the AI seats ([`start_commander`]). A deck must fit the
/// requested format.
pub(super) fn requested_game(request: &StartRequest) -> Result<StartGame, SessionError> {
    let opponent = crate::ai::opponent(request);
    let selected = request
        .normalized_mode(&DECKS)
        .map_err(|error| invalid(error.to_string()))?;
    // A legacy request without a format never opted into Commander. Requests that
    // require a module must go through start_mode with its descriptor.
    if selected.module.is_some()
        || !selected.options.is_empty()
        || (selected.id == vellum_protocol::COMMANDER_FORMAT
            && request.mode.is_none()
            && request.format.is_none())
    {
        return Err(SessionError::Deck {
            reason: Msg::error_cause(format!("missing mode descriptor for {}", selected.id)),
        });
    }
    let seed = request
        .seed
        .map_or_else(super::control::clock_seed, u64::from);
    let start = if selected.id == vellum_protocol::COMMANDER_FORMAT {
        // The default of 3 opponents is the start screen's; a request naming none is a duel.
        start_commander(
            &request.deck,
            request.opponents.unwrap_or(1),
            &opponent,
            seed,
        )
    } else {
        start_table(
            &request.deck,
            request.opponent_deck.as_deref(),
            request.opponents.unwrap_or(1),
            &opponent,
            seed,
        )
    }?;
    for_ante(start, request.ante)
}

/// Builds the [`StartGame`] for `deck` (a key in `vellum_protocol::DECKS`) against `opponent`,
/// dealt from `seed`. A constructed deck is the mirror; a shared deck is the one library both
/// players draw from (`decks[0]`, with `decks[1]` empty).
///
/// # Errors
///
/// When `deck` is not a known key, naming the valid keys.
pub fn start_game(deck: &str, opponent: &str, seed: u64) -> Result<StartGame, SessionError> {
    start_match(deck, None, opponent, seed)
}

/// Builds the [`StartGame`] for the human's `deck` and the opponent's `opponent_deck`, each a
/// key in `vellum_protocol::DECKS` or `vellum_protocol::RANDOM_DECK`, against `opponent`,
/// dealt from `seed`. A random deck is one of the constructed decks, picked from `seed`, so the
/// same seed plays the same decks. No `opponent_deck` plays the mirror. A shared deck is the
/// one library both players draw from (`decks[0]`, with `decks[1]` empty), and then
/// `opponent_deck` is ignored.
///
/// # Errors
///
/// When a deck is not a known key, or `opponent_deck` names a shared deck, naming the valid
/// keys.
pub fn start_match(
    deck: &str,
    opponent_deck: Option<&str>,
    opponent: &str,
    seed: u64,
) -> Result<StartGame, SessionError> {
    start_table(deck, opponent_deck, 1, opponent, seed)
}

/// Builds the [`StartGame`] as [`start_match`] does, for a table of the human in seat 0 and
/// `opponents` AI seats after them, each playing `opponent_deck` (or the mirror) with the
/// agent `opponent`. A shared deck seats two, so it takes one opponent.
///
/// # Errors
///
/// As [`start_match`], and when the format does not seat that many players.
pub fn start_table(
    deck: &str,
    opponent_deck: Option<&str>,
    opponents: u8,
    opponent: &str,
    seed: u64,
) -> Result<StartGame, SessionError> {
    let deck = chosen_deck(deck, seed)?;
    if !deck.commanders.is_empty() {
        return Err(SessionError::Deck {
            reason: Msg::error_cause("a Commander deck plays only a Commander game".to_owned()),
        });
    }
    let seats = 1 + usize::from(opponents);
    // Standalone engine callers use the frozen named deck catalog.
    let format = if deck.shared {
        Format::shared_deck()
    } else {
        Format::CONSTRUCTED
    };
    check_seats(format, seats)?;
    let mut start = StartGame::table(format, seed, seats, vec![Seat::P0], opponent);
    start.decks[0] = owned(deck.list);
    start.sideboards[0] = owned(deck.sideboard);
    if !deck.shared {
        let theirs = match opponent_deck {
            // Use another stream so two random choices need not pick the same deck.
            Some(key) => chosen_deck(key, seed ^ OPPONENT_STREAM)?,
            None => deck,
        };
        if theirs.shared || !theirs.commanders.is_empty() {
            return Err(unknown_deck(opponent_deck.unwrap_or_default(), true));
        }
        start.decks[1..].fill(owned(theirs.list));
        start.sideboards[1..].fill(owned(theirs.sideboard));
    }
    Ok(start)
}

/// Builds a standalone test deal for Commander: the human in seat 0 playing `deck` (a key of a
/// `vellum_protocol::DECKS` entry whose format is Commander) and `opponents` AI seats after
/// them, playing the other Commander decks in the frozen test catalog's order, starting over
/// when there are more opponents than other decks. Each seat's commanders are its
/// sideboard, which `ReplayFile::setup` puts into the command zone (a Commander game has no
/// sideboard, CR 903.5f).
///
/// # Errors
///
/// When `deck` is no Commander deck, or the format does not seat `opponents` + 1 players.
pub fn start_commander(
    deck: &str,
    opponents: u8,
    opponent: &str,
    seed: u64,
) -> Result<StartGame, SessionError> {
    let commander_decks: Vec<&'static str> = (vellum_protocol::DECKS.iter())
        .filter(|choice| choice.format == Some(vellum_protocol::COMMANDER_FORMAT))
        .map(|choice| choice.key)
        .collect();
    if !commander_decks.contains(&deck) {
        return Err(unknown_deck(deck, false));
    }
    let seats = 1 + usize::from(opponents);
    check_seats(Format::COMMANDER, seats)?;
    let mut start = StartGame::table(Format::COMMANDER, seed, seats, vec![Seat::P0], opponent);
    let others = commander_decks
        .into_iter()
        .filter(|&key| key != deck)
        .cycle();
    for (index, key) in std::iter::once(deck)
        .chain(others)
        .chain(std::iter::repeat(deck))
        .take(seats)
        .enumerate()
    {
        let named = decks::named(key).ok_or_else(|| unknown_deck(key, false))?;
        if named.commanders.is_empty() {
            return Err(unknown_deck(key, false));
        }
        start.decks[index] = owned(named.list);
        start.sideboards[index] = named
            .commanders
            .iter()
            .map(|&name| (1, name.to_owned()))
            .collect();
    }
    Ok(start)
}

/// `start`, played for ante if `ante`.
///
/// # Errors
///
/// When `ante` and the game shares a deck, whose cards have no owner to ante them.
fn for_ante(mut start: StartGame, ante: bool) -> Result<StartGame, SessionError> {
    if ante && !start.format.allows_ante() {
        return Err(SessionError::Deck {
            reason: Msg::error_cause("a shared deck can't be played for ante".to_owned()),
        });
    }
    start.ante = ante;
    Ok(start)
}

/// What `seed` is mixed with to pick the opponent's random deck.
const OPPONENT_STREAM: u64 = 0x9E37_79B9_7F4A_7C15;

/// The deck `key` names: a deck of `vellum_protocol::DECKS`, or for
/// `vellum_protocol::RANDOM_DECK` one of its constructed decks, picked from `seed`.
fn chosen_deck(key: &str, seed: u64) -> Result<decks::NamedDeck, SessionError> {
    let key = if key == vellum_protocol::RANDOM_DECK {
        let constructed: Vec<&str> = (vellum_protocol::DECKS.iter())
            .filter(|choice| !choice.shared && choice.format.is_none())
            .map(|choice| choice.key)
            .collect();
        let mixed = SplitMix64::new(seed).next_u64();
        let at = usize::try_from(mixed % constructed.len() as u64).unwrap_or_default();
        constructed[at]
    } else {
        key
    };
    decks::named(key).ok_or_else(|| unknown_deck(key, false))
}

/// The error for a deck key the session does not know, naming the keys it does, or only the
/// constructed ones when `constructed`.
fn unknown_deck(key: &str, constructed: bool) -> SessionError {
    let keys: Vec<&str> = (vellum_protocol::DECKS.iter())
        .filter(|choice| !constructed || choice.mode_id == vellum_protocol::CONSTRUCTED_MODE)
        .map(|choice| choice.key)
        .chain([vellum_protocol::RANDOM_DECK])
        .collect();
    SessionError::Deck {
        reason: Msg::error_deck_unknown_deck(format!("{key:?}"), keys.join(", ")),
    }
}
