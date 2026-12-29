//! The colors each player marked on a card as they built their deck, such as the two circled on
//! Cryptic Spires.
//!
//! Implements: CR 207.5
//!
//! Copies of one card with different marks take different game indices in the same definition, so
//! a mark goes where the index goes: through every zone, and into the copiable values of whatever
//! copies the card. The state holds nothing for it, and a game with no marked card has an empty
//! list here.

use vellum_card::{Ability, CardDef, Colors, DeckEntry, marked_entry};

use super::{GameTable, TableError};
use crate::copiable::Copiable;
use crate::ids::CardId;
use crate::layout::Layout;
use crate::object::ObjectRef;
use crate::state::State;

/// The marked cards of a game: each one's game index and its colors.
#[derive(Clone, Debug, Default)]
pub(super) struct DeckColors(Vec<(usize, Colors)>);

impl DeckColors {
    #[inline]
    fn of(&self, index: usize) -> Colors {
        (self.0.iter())
            .find(|&&(marked, _)| marked == index)
            .map_or(Colors::NONE, |&(_, colors)| colors)
    }

    /// The game index of `def` with `colors` marked, which is added to `defs` if no card before
    /// it had both.
    pub(super) fn index(
        &mut self,
        defs: &mut Vec<&'static CardDef>,
        def: &'static CardDef,
        colors: Colors,
    ) -> Result<usize, TableError> {
        // [CR 207.5]: "an ability that instructs a player to circle two of those colors as they
        // create their deck". An entry with no marks is kept, and makes no mana (see CR 106.5).
        if colors != Colors::NONE && asked(def) != Some(colors.0.count_ones()) {
            return Err(TableError::DeckColors { card: def.name });
        }
        let known = (defs.iter().enumerate())
            .position(|(i, d)| std::ptr::eq(*d, def) && self.of(i) == colors);
        if let Some(i) = known {
            return Ok(i);
        }
        defs.push(def);
        if colors != Colors::NONE {
            self.0.push((defs.len() - 1, colors));
        }
        Ok(defs.len() - 1)
    }
}

/// How many colors `def` has its player mark, if it asks for any.
fn asked(def: &CardDef) -> Option<u32> {
    (def.front().abilities.iter())
        .find_map(Ability::deck_colors_marked)
        .map(u32::from)
}

impl GameTable {
    /// The colors marked on the card at `card` as its deck was built ([CR 207.5]): "The mana
    /// symbol of each circled color is considered part of that card’s printed rules text".
    ///
    /// [CR 207.5]: https://yawgatog.com/resources/magic-rules/#R2075
    #[inline]
    pub fn marked_colors(&self, card: impl CardId) -> Colors {
        self.deck_colors.of(card.index())
    }

    /// What a decklist calls the card at `card`: its name, and the colors marked on it if any
    /// are ([`vellum_card::DeckEntry`]).
    pub fn entry_name(&self, card: impl CardId) -> &'static str {
        marked_entry(self.def(card).name, self.marked_colors(card))
    }

    /// The game index of the card or token called `name`, if the game can contain it. A name
    /// with marked colors finds the card with those marks, and a name without them the first
    /// card of that name if none is unmarked.
    pub fn index_named<C: CardId>(&self, name: &str) -> Option<C> {
        let entry = DeckEntry::read(name);
        let named = |i: usize| self.defs[i].name == entry.name;
        (0..self.defs.len())
            .find(|&i| named(i) && self.deck_colors.of(i) == entry.colors)
            .or_else(|| (0..self.defs.len()).find(|&i| named(i) && entry.colors == Colors::NONE))
            .map(C::from_index)
    }

    /// The first game index with the definition of `card`: the number under which a player names
    /// it ([`GameTable::names`]), whatever is marked on it.
    pub fn name_index<C: CardId>(&self, card: C) -> C {
        if self.deck_colors.0.is_empty() {
            return card;
        }
        self.index_of(self.def(card)).unwrap_or(card)
    }

    /// A card in a deck, sideboard or command zone that asks its player to mark colors and has no
    /// marks: the deck is unfinished.
    pub fn unmarked_card(&self) -> Option<&'static str> {
        ([&self.decks, &self.sideboards, &self.commanders].into_iter())
            .flatten()
            .flatten()
            .find(|&&i| asked(self.defs[i]).is_some() && self.deck_colors.of(i) == Colors::NONE)
            .map(|&i| self.defs[i].name)
    }
}

/// The colors marked on the card that `values` describe (see CR 707.2, since the marks are rules
/// text). A merged permanent whose top card has none, and a copy of one, have those of a card
/// under it, whose abilities they have too (see CR 702.140e).
fn marks_among<L: Layout>(t: &GameTable, values: Copiable<L>) -> Colors {
    std::iter::once(values.record(t).0)
        .chain(values.merged_faces(t).map(|(card, _)| card))
        .map(|card| t.marked_colors(card))
        .find(|&colors| colors != Colors::NONE)
        .unwrap_or(Colors::NONE)
}

impl<L: Layout> State<L> {
    /// What a decklist calls the card behind `slot` ([`GameTable::entry_name`]), whatever it is a
    /// copy of now.
    pub fn entry_name(&self, t: &GameTable, slot: L::Slot) -> &'static str {
        t.entry_name(self.card_really_is(slot))
    }

    /// The colors marked on the object in `slot`, or on the card it is a copy of. A face-down
    /// permanent has none.
    #[cold]
    #[inline(never)]
    pub fn deck_colors(&self, t: &GameTable, slot: L::Slot) -> Colors {
        if t.deck_colors.0.is_empty() {
            return Colors::NONE;
        }
        marks_among(t, self.copiable(slot))
    }

    /// [`State::deck_colors`] of `source`, read as it last was if it has left (see CR 608.2h).
    #[cold]
    #[inline(never)]
    pub fn deck_colors_of(&self, t: &GameTable, source: ObjectRef<L>) -> Colors {
        if self.is_current(source) {
            self.deck_colors(t, source.slot)
        } else {
            (self.last_known(source)).map_or(Colors::NONE, |row| marks_among(t, row.copiable))
        }
    }
}
