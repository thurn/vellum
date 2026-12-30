//! The cards at one end of a library or a graveyard, which keep their order.
//!
//! Implements: none. The parent module declares the rules for how many there are.

use vellum_card::{Amount, Filter, Players};

use crate::bitboard::Bitboard;
use crate::interpret::scene::Scene;
use crate::layout::Layout;

impl<L: Layout> Scene<'_, L> {
    /// The top cards of each player's library, in their original zone. See [CR 401.2]:
    /// "Each library must be kept in a single face-down pile."
    ///
    /// [CR 401.2]: https://yawgatog.com/resources/magic-rules/#R4012
    pub(in crate::interpret::scene) fn library_top(
        &self,
        players: Players,
        count: Amount,
    ) -> Bitboard<L::Slot> {
        let count = self.top_count(count);
        let mut cards = Bitboard::EMPTY;
        for player in self.players(players).in_seat_order() {
            cards |= self.s.library_cards_from_top(player).take(count).collect();
        }
        cards
    }

    /// The top `count` cards of its controller's graveyard as it is now, or all of fewer
    /// (see [CR 404.2]): "Each graveyard is kept in a single face-up pile."
    ///
    /// [CR 404.2]: https://yawgatog.com/resources/magic-rules/#R4042
    #[cold]
    pub(in crate::interpret::scene) fn graveyard_top(&self, count: u8) -> Bitboard<L::Slot> {
        (self.s.graveyard(self.you()).iter().rev().copied())
            .filter(|&slot| self.s.card_behind(slot).is_some())
            .take(usize::from(count))
            .collect()
    }

    /// One card of each player's graveyard: with `top`, the card put there last among those the
    /// filter accepts; with no filter to read, the card that has been there longest (see
    /// [CR 404.2]): "Each graveyard is kept in a single face-up pile."
    ///
    /// [CR 404.2]: https://yawgatog.com/resources/magic-rules/#R4042
    #[cold]
    pub(in crate::interpret::scene) fn graveyard_end(
        &self,
        players: Players,
        top: Option<Filter>,
    ) -> Bitboard<L::Slot> {
        let mut cards = Bitboard::EMPTY;
        for player in self.players(players).in_seat_order() {
            let pile = self.s.graveyard(player);
            let is_card = |&slot: &L::Slot| self.s.card_behind(slot).is_some();
            let found = match top {
                Some(filter) => pile
                    .iter()
                    .rev()
                    .copied()
                    .filter(is_card)
                    .find(|&slot| !self.passing(Bitboard::single(slot), filter).is_empty()),
                None => pile.iter().copied().find(is_card),
            };
            if let Some(slot) = found {
                cards.insert(slot);
            }
        }
        cards
    }

    /// The bottom cards of each player's library, in their original zone. See [CR 401.2]:
    /// "Each library must be kept in a single face-down pile."
    ///
    /// [CR 401.2]: https://yawgatog.com/resources/magic-rules/#R4012
    pub(in crate::interpret::scene) fn library_bottom(
        &self,
        players: Players,
        count: Amount,
    ) -> Bitboard<L::Slot> {
        let count = self.top_count(count);
        let mut cards = Bitboard::EMPTY;
        for player in self.players(players).in_seat_order() {
            cards |= self
                .s
                .library_cards_from_bottom(player)
                .take(count)
                .collect();
        }
        cards
    }

    /// Each player's library without its bottom `kept` cards, which is nothing of a library that
    /// holds no more.
    #[cold]
    #[inline(never)]
    pub(in crate::interpret::scene) fn all_but_library_bottom(
        &self,
        players: Players,
        kept: u8,
    ) -> Bitboard<L::Slot> {
        let mut cards = Bitboard::EMPTY;
        for player in self.players(players).in_seat_order() {
            let from_bottom = self.s.library_cards_from_bottom(player);
            cards |= from_bottom.skip(usize::from(kept)).collect();
        }
        cards
    }

    /// How many cards "the top N cards" takes, its amount read once as the instruction applies
    /// (see CR 608.2h): "If an effect requires information from the game (such as the number
    /// of creatures on the battlefield), the answer is determined only once, when the effect
    /// is applied." A negative amount takes none. An amount too large for the state to
    /// hold ([`Full`]) is larger than any library, so it takes every card.
    pub(crate) fn top_count(&self, count: Amount) -> usize {
        if let Amount::Fixed(n) = count {
            return usize::from(n);
        }
        self.value(count).map_or(usize::MAX, |n| {
            usize::try_from(n.max(0)).unwrap_or(usize::MAX)
        })
    }
}
