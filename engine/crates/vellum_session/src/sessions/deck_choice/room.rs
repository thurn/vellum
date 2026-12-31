//! A room keeps the selected rules and deck order until it closes.

use super::{check_seats, decks, for_ante, invalid, owned, unknown_deck};
use crate::{Format, SessionError, StartGame, check_supplement, listed_supplement};
use vellum_engine::CardTable;
use vellum_messages::Msg;
use vellum_module::{DeckRole, Mode, Play, SeatChoice, SplitMix64};
use vellum_protocol::{CONSTRUCTED_MODE, RANDOM_DECK};
use vellum_protocol::{DECKS, SeatSupplement, SelectedMode, SupplementLists};

#[derive(Clone, Debug)]
pub struct RoomMode {
    id: &'static str,
    format: Format,
    keys: Vec<&'static str>,
    rules: Option<&'static Mode>,
}

impl PartialEq for RoomMode {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for RoomMode {}

impl RoomMode {
    /// A room without an installed descriptor can only play Constructed.
    pub fn resolve(selected: &SelectedMode, rules: Option<&'static Mode>) -> Option<Self> {
        if let Some(mode) = rules {
            return (mode.id.as_str() == selected.id).then(|| Self {
                id: mode.id.as_str(),
                format: mode.format,
                keys: mode.decks.iter().map(|deck| deck.key).collect(),
                rules,
            });
        }
        if selected.id != CONSTRUCTED_MODE
            || selected.module.is_some()
            || !selected.options.is_empty()
        {
            return None;
        }
        let id = CONSTRUCTED_MODE;
        let keys = DECKS
            .iter()
            .filter(|deck| deck.mode_id == id)
            .map(|deck| deck.key)
            .collect();
        Some(Self {
            id,
            format: Format::CONSTRUCTED,
            keys,
            rules,
        })
    }

    /// The active module's ID when the room uses an installed rules descriptor.
    pub fn module_id(&self) -> Option<&'static str> {
        self.rules.map(|mode| mode.id.as_str())
    }

    pub fn format(&self) -> Format {
        self.format
    }

    pub fn shared(&self) -> bool {
        self.format.decks().contains(&DeckRole::SharedLibrary)
    }

    pub fn offers(&self, key: &str) -> bool {
        if key == RANDOM_DECK {
            !self.shared() && !self.keys.is_empty()
        } else {
            self.keys.contains(&key)
        }
    }

    /// What the deck with this key brings when its player submits nothing.
    pub fn listed_supplement(&self, key: &str) -> SupplementLists {
        (self
            .rules
            .and_then(|mode| mode.decks.iter().find(|deck| deck.key == key)))
        .map_or_default(|deck| listed_supplement(deck.lists))
    }

    /// Whether a player here may submit `lists`. A limited pool is dealt as the game starts, so
    /// [`StartGame::bring`] is what refuses a limited pick that was not opened.
    ///
    /// # Errors
    ///
    /// The first rule that the lists break.
    pub fn check_supplement(&self, cards: &CardTable, lists: &SupplementLists) -> Result<(), Msg> {
        let limited = self.rules.is_some_and(|mode| mode.limited);
        let supplement = SeatSupplement {
            lists: lists.clone(),
            pool: limited.then(|| lists.clone()),
        };
        check_supplement(cards, &supplement).map(|_| ())
    }

    /// Resolve random picks in seat order. Unpicked AI seats remain the mode's
    /// choice. Check the complete deal before the host freezes the room.
    pub fn start(
        &self,
        cards: &'static CardTable,
        selected: &SelectedMode,
        seats: &[SeatChoice<'_>],
        seed: u64,
        agent: &str,
        ante: bool,
    ) -> Result<StartGame, SessionError> {
        check_seats(self.format, seats.len())?;
        if selected.id != self.id || !seats[0].human {
            return Err(invalid("invalid room mode or host"));
        }
        let mut picks = seats.to_vec();
        for (at, choice) in picks.iter_mut().enumerate() {
            let needs_pick = choice.human && (at == 0 || !self.shared());
            if choice.seat.index() != at || needs_pick != choice.deck.is_some() {
                return Err(invalid("invalid room seat or missing pick"));
            }
            if let Some(key) = choice.deck {
                if !self.offers(key) {
                    return Err(unknown_deck(key, false));
                }
                if key == RANDOM_DECK {
                    let stream = (at as u64).wrapping_mul(0xD1B5_4A32_D192_ED03);
                    let random = SplitMix64::new(seed.wrapping_add(stream)).next_u64();
                    let index =
                        usize::try_from(random % self.keys.len() as u64).unwrap_or_default();
                    choice.deck = Some(self.keys[index]);
                }
            }
        }
        let start = if let Some(mode) = self.rules {
            StartGame::resolve_mode(cards, mode, selected, Play::Room, &picks, seed, agent)?
        } else {
            self.constructed_start(&picks, seed, agent)?
                .checked(cards)?
        };
        for_ante(start, ante)
    }

    fn constructed_start(
        &self,
        picks: &[SeatChoice<'_>],
        seed: u64,
        agent: &str,
    ) -> Result<StartGame, SessionError> {
        let humans = picks
            .iter()
            .filter(|pick| pick.human)
            .map(|pick| pick.seat)
            .collect();
        let mut start = StartGame::table(self.format, seed, picks.len(), humans, agent);
        let host = picks[0].deck.ok_or_else(|| invalid("missing host deck"))?;
        for (index, pick) in picks.iter().enumerate() {
            let key = pick.deck.unwrap_or(host);
            let deck = decks::named(key).ok_or_else(|| unknown_deck(key, false))?;
            start.decks[index] = owned(deck.list);
            start.sideboards[index] = owned(deck.sideboard);
        }
        Ok(start)
    }
}
