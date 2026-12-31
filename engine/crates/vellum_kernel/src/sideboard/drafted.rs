//! The cards a player drafted that are not in their deck, and which cards of the deck may exile
//! them before the game ([`vellum_card::Drafting::ExileBeforeShuffle`]).
//!
//! Implements: CR 905.1d

use vellum_card::{Ability, Types};

use super::read_faces;
use crate::ids::{CardId, Seat};
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

impl<L: Layout> State<L> {
    /// The places in `player`'s sideboard list, one bit for each, of the cards that `card`, a card
    /// of their deck, may exile now. A card already exiled is not among them. Empty where they are
    /// fewer than the card asks for, for a card that exiles none, and for a player who did not draft.
    ///
    /// A player who drafted has no other sideboard than the cards they drafted and left out of
    /// their deck ([CR 905.1d]): "all the cards a player has drafted become that player’s card
    /// pool. The player builds their deck from only these cards and any number of basic land cards."
    /// A card removed from the draft is in no pool, so no sideboard has it.
    ///
    /// [CR 905.1d]: https://yawgatog.com/resources/magic-rules/#R9051d
    pub fn exilable_before_shuffle(&self, t: &GameTable, player: Seat, card: L::Card) -> u16 {
        if !t.has_draft_notes(player) {
            return 0;
        }
        let Some((types, least, _)) = t.exiles_before_shuffle(card) else {
            return 0;
        };
        let places = self
            .sideboard(t, player)
            .filter(|&(_, other)| read_faces(t.def(other)).any(|face| face.types.intersects(types)))
            .fold(0u16, |places, (index, _)| places | 1 << index);
        if places.count_ones() < u32::from(least) {
            0
        } else {
            places
        }
    }

    /// The next card in `player`'s library, in the order of the game's cards, after `after`, or the
    /// first for none, that may exile cards they drafted ([`State::exilable_before_shuffle`]), and
    /// how many copies of it are there. The library is the player's deck until opening hands are
    /// drawn, and that order says nothing of where a card is in it.
    pub fn exiler_before_shuffle(
        &self,
        t: &GameTable,
        player: Seat,
        after: Option<L::Card>,
    ) -> Option<(L::Card, u8)> {
        if !t.has_draft_notes(player) {
            return None;
        }
        let copies: Vec<L::Card> = (self.library(player).iter())
            .filter_map(|&slot| self.card_behind(slot))
            .collect();
        let card = (copies.iter().copied())
            .filter(|&card| after.is_none_or(|after| card > after))
            .filter(|&card| self.exilable_before_shuffle(t, player, card) != 0)
            .min()?;
        let count = copies.iter().filter(|&&copy| copy == card).count();
        Some((card, u8::try_from(count).unwrap_or(u8::MAX)))
    }
}

impl GameTable {
    /// What the ability of `card` that exiles drafted cards says
    /// ([`vellum_card::Ability::exiles_before_shuffle`]).
    pub fn exiles_before_shuffle<C: CardId>(&self, card: C) -> Option<(Types, u8, bool)> {
        (self.def(card).front().abilities.iter()).find_map(Ability::exiles_before_shuffle)
    }
}
