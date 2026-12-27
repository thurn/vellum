//! Who discarded which cards in the resolution so far
//! ([`vellum_card::Objects::DiscardedBy`], [`vellum_card::Players::DidntDiscard`]).
//!
//! Implements: none. The discard module declares the rules of discarding (CR 701.9).

use vellum_card::Filter;

use super::Scene;
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::layout::Layout;
use crate::state::Zone;

impl<L: Layout> Scene<'_, L> {
    /// The cards that anyone discarded in the last instruction to discard, each while it is in the
    /// graveyard or in exile (see CR 701.17c): found in the public zone it moved to from the hand.
    #[cold]
    #[inline(never)]
    pub(super) fn discarded(&self) -> Bitboard<L::Slot> {
        self.discarded_by(self.s.players())
            .filter(|slot| matches!(self.s.object(slot).zone(), Zone::Graveyard | Zone::Exile))
    }

    /// The cards that `who` discarded in the last instruction to discard, wherever a replacement
    /// effect put them. One that has moved on since is a new object (see CR 400.7).
    #[cold]
    #[inline(never)]
    pub(super) fn discarded_by(&self, who: PlayerSet) -> Bitboard<L::Slot> {
        let mut cards = Bitboard::EMPTY;
        for &(player, card) in &self.registers.discarded {
            if who.contains(player) && self.s.is_current(card) {
                cards.insert(card.slot);
            }
        }
        cards
    }

    /// The opponents who discarded no card that passes `filter` in the last instruction to
    /// discard: a player who had no card is one of them (see CR 609.3).
    #[cold]
    #[inline(never)]
    pub(super) fn didnt_discard(&self, filter: Filter) -> PlayerSet {
        let opponents = self.s.opponents_of(self.you());
        let mut who = opponents;
        for player in self.s.players_in_turn_order(opponents) {
            let theirs = self.discarded_by(PlayerSet::only(player));
            if !self.passing(theirs, filter).is_empty() {
                who = who.without(player);
            }
        }
        who
    }
}
