//! Who discarded which cards in the resolution so far
//! ([`vellum_card::Objects::DiscardedBy`], [`vellum_card::Players::DidntDiscard`]).
//!
//! Implements: none. The discard module declares the rules of discarding (CR 701.9).

use vellum_card::{Filter, Objects};

use super::Scene;
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::query::Copiable;
use crate::state::Zone;

impl<L: Layout> Scene<'_, L> {
    /// The cards a later instruction can choose from the graveyard or exile (see CR 400.7j).
    /// A discard revealed into a library contributes only to characteristic queries.
    #[cold]
    #[inline(never)]
    pub(super) fn discarded(&self) -> Bitboard<L::Slot> {
        self.discarded_by(self.s.players())
            .filter(|slot| matches!(self.s.object(slot).zone(), Zone::Graveyard | Zone::Exile))
    }

    /// The cards exiled for any of `who` that are still in exile
    /// ([`vellum_card::Objects::MovedForPlayer`]).
    #[cold]
    #[inline(never)]
    pub(super) fn moved_for(&self, who: PlayerSet) -> Bitboard<L::Slot> {
        let mut cards = Bitboard::EMPTY;
        for &(player, card) in &self.registers.moved_for {
            if who.contains(player)
                && self.s.is_current(card)
                && self.s.object(card.slot).zone() == Zone::Exile
            {
                cards.insert(card.slot);
            }
        }
        cards
    }

    /// The cards that `who` discarded into a public zone. One that has moved on since is a new
    /// object (see CR 400.7).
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

    /// A card revealed into a library still has characteristics (see CR 701.9c), even though
    /// the effect cannot find it there (see CR 400.7j). Read the saved card for questions
    /// about the discard, never for instructions that act on the card.
    pub(in crate::interpret) fn revealed_discards(
        &self,
        named: Objects,
    ) -> impl Iterator<Item = (Seat, Copiable<L>)> + '_ {
        let (cards, filter) = if let Objects::Matching(cards, filter) = named {
            (*cards, filter)
        } else {
            (named, Filter::Any)
        };
        let who = if self.registers.revealed_discards.is_empty() {
            PlayerSet::NOBODY
        } else if cards == Objects::Discarded {
            self.s.players()
        } else if let Objects::DiscardedBy(players) = cards {
            self.players(*players)
        } else {
            PlayerSet::NOBODY
        };
        self.registers
            .revealed_discards
            .iter()
            .copied()
            .filter(move |&(player, card)| {
                who.contains(player) && self.revealed_passes(player, card, filter)
            })
    }

    fn revealed_passes(&self, player: Seat, card: Copiable<L>, filter: Filter) -> bool {
        if let Filter::SharesCardTypeWith(others) = filter {
            return card.types(self.t).intersects(self.types_among(*others));
        }
        let def = self.t.def(card.record(self.t).0);
        crate::filter::matches_outside(&filter, def, player, &self.words(), 0)
    }

    /// "If the discarded card was ...", including cards revealed into a library (see CR 701.9c).
    pub(super) fn discarded_is(&self, names: Objects, filter: Filter) -> bool {
        let objects = self.objects(names);
        let mut any = !objects.is_empty();
        for (player, card) in self.revealed_discards(names) {
            if !self.revealed_passes(player, card, filter) {
                return false;
            }
            any = true;
        }
        any && self.passing(objects, filter) == objects
    }

    /// The opponents who discarded fewer than `least` cards that pass `filter` in the last
    /// instruction to discard: a player who had too few cards is one of them (see CR 609.3).
    #[cold]
    #[inline(never)]
    pub(super) fn didnt_discard(&self, filter: Filter, least: u8) -> PlayerSet {
        let opponents = self.s.opponents_of(self.you());
        let mut who = opponents;
        for player in self.s.players_in_turn_order(opponents) {
            let theirs = self.discarded_by(PlayerSet::only(player));
            let revealed = (self.registers.revealed_discards.iter())
                .filter(|&&(by, card)| by == player && self.revealed_passes(by, card, filter))
                .count();
            let found = usize::try_from(self.s.unstacked(self.passing(theirs, filter)).count())
                .unwrap_or(usize::MAX)
                .saturating_add(revealed);
            if found >= usize::from(least) {
                who = who.without(player);
            }
        }
        who
    }
}
