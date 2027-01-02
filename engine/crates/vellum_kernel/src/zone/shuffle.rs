//! The library shuffle that sets selected cards aside and places them on top.
//!
//! Implements: none. The rules for shuffling belong to the rules crate.

use crate::bitboard::Bitboard;
use crate::event::Sink;
use crate::fixed::Full;
use crate::ids::{Seat, Slot, SlotId as _};
use crate::layout::{Layout, PileCards, Piles, Queue};
use crate::state::{State, Zone, ZoneKey};
use crate::zone::Place;

impl<L: Layout> State<L> {
    /// Shuffles a library.
    ///
    /// See [CR 701.24a](https://yawgatog.com/resources/magic-rules/#R70124a): "To shuffle a library or
    /// a face-down pile of cards, randomize the cards within it so that no player knows their
    /// order."
    ///
    /// Slots are public handles (architecture §13), so randomizing the order of the slots alone
    /// would let a player follow a card they know through the shuffle. The identities are dealt
    /// anew among the shuffled slots and every player forgets them; then the slots are reordered.
    /// See [CR 701.20d](https://yawgatog.com/resources/magic-rules/#R70120d): "If cards in a player's
    /// library are shuffled or otherwise reordered, any revealed cards that are reordered stop
    /// being revealed and become new objects."
    ///
    /// In the shared-deck format either player's library is the shared one.
    pub fn shuffle_library(&mut self, player: Seat) -> Result<(), Full> {
        let list = self.pile_of(player);
        let has_tokens = self
            .zones
            .library
            .list(list)
            .iter()
            .any(|&slot| self.object(slot).is_token());
        if !has_tokens {
            let library = self.zones.library.clone();
            let mut rng = self.rng.shuffle;
            self.rebind(library.list(list), &mut rng)?;
            self.rng.shuffle = rng;
            self.rng.shuffle.shuffle(self.zones.library.list_mut(list));
            return Ok(());
        }
        // Only cards are shuffled (see CR 701.24a); tokens temporarily in the library cease to
        // exist as a state-based action (see CR 704.5d) and must not alter the card order.
        let cards: Vec<L::Slot> = self
            .zones
            .library
            .list(list)
            .iter()
            .copied()
            .filter(|&slot| !self.object(slot).is_token())
            .collect();
        let mut rng = self.rng.shuffle;
        self.rebind(&cards, &mut rng)?;
        let mut shuffled = cards;
        rng.shuffle(&mut shuffled);
        self.rng.shuffle = rng;
        let mut next = shuffled.into_iter();
        let len = self.zones.library.list(list).len();
        for i in 0..len {
            let slot = self.zones.library.list(list)[i];
            if !self.object(slot).is_token() {
                self.zones.library.list_mut(list)[i] =
                    next.next().expect("same number of non-token cards");
            }
        }
        Ok(())
    }

    /// Moves a player's opening hand back onto their library before a mulligan shuffle.
    /// The moves are reported in card definition order. After a restart, the library keeps that
    /// order so renumbering slots gives the same hand. For ordinary openings, sorting the returned
    /// cards by slot preserves the seeded permutation used by recorded games.
    pub fn return_opening_hand(&mut self, sink: &mut Sink<L>, player: Seat) -> Result<(), Full> {
        let previous_top = self.library(player).len();
        for &slot in self.hand_by_definition(player).iter() {
            self.move_object(sink, slot, Zone::Library, Place::Top)?;
        }
        if !self.restarted() {
            let list = self.pile_of(player);
            crate::sorting::sort(&mut self.zones.library.list_mut(list)[previous_top..]);
        }
        Ok(())
    }

    /// Shuffles a player's opening hand back into their library as one mulligan operation.
    /// See [CR 103.5]: "To take a mulligan, a player shuffles the cards in their hand back into
    /// their library, draws a new hand of cards equal to their starting hand size".
    ///
    /// [CR 103.5]: https://yawgatog.com/resources/magic-rules/#R1035
    pub fn shuffle_opening_hand(&mut self, sink: &mut Sink<L>, player: Seat) -> Result<(), Full> {
        self.return_opening_hand(sink, player)?;
        self.shuffle_library(player)
    }

    /// Randomizes the library below `on_top`, keeping those cards in their relative order.
    /// See [CR 701.24b]: "the found cards aren't included in the shuffle, even though
    /// they remain in the library at that time." All public handles in the library are
    /// rebound, including those for the known cards, so an opponent who knew a card before
    /// the search cannot tell if it was picked by tracking its old handle.
    /// Returns the new handles of the cards placed on top, known to the searching player.
    ///
    /// [CR 701.24b]: https://yawgatog.com/resources/magic-rules/#R70124b
    #[cold]
    #[inline(never)]
    pub fn shuffle_library_under(
        &mut self,
        player: Seat,
        on_top: Bitboard<L::Slot>,
    ) -> Result<Bitboard<L::Slot>, Full> {
        let pile = self.pile_of(player);
        let mut libraries = self.zones.library.clone();
        let slots = libraries.list_mut(pile);
        let library = self.zone(ZoneKey::Of(player, Zone::Library));
        debug_assert!((on_top & !library).is_empty());
        let mut cards: PileCards<L> = Default::default();
        for &slot in slots.iter() {
            if self.object(slot).incarnation == u16::MAX {
                return Err(Full::here());
            }
            if !on_top.contains(slot) {
                cards.push(self.object(slot).card)?;
            }
        }
        let below = cards.len();
        for &slot in slots.iter().filter(|&&slot| on_top.contains(slot)) {
            cards.push(self.object(slot).card)?;
        }

        let mut rng = self.rng.shuffle;
        // The slots in the order `cards` holds their cards.
        let from: Vec<L::Slot> = if self.follows_identities() {
            let (above, under): (Vec<_>, Vec<_>) =
                slots.iter().partition(|&&slot| on_top.contains(slot));
            under.into_iter().chain(above).collect()
        } else {
            Vec::new()
        };
        let before = rng;
        rng.shuffle(&mut cards.as_mut_slice()[..below]);
        rng.shuffle(slots);
        if !from.is_empty() {
            self.deal_first_owners(&from, slots, below, before);
        }
        for (&slot, &card) in slots.iter().zip(cards.iter()) {
            let object = self.object_mut(slot);
            object.card = card;
            object.incarnation += 1;
        }
        let top = slots[below..].iter().copied().collect();
        self.zones.library.list_mut(pile).copy_from_slice(slots);
        self.rng.shuffle = rng;
        self.forget_rebound(library);
        self.knowledge[player.index()] |= top;
        if let Some(sharer) = self.sharer(player) {
            self.knowledge[sharer.index()] |= top;
        }
        Ok(top)
    }

    /// Randomizes the unseen cards of every library without emitting events or triggers.
    ///
    /// This sits outside the Comprehensive Rules (skipping the library-shuffling rules, see
    /// CR 701.24, and any shuffle triggers): it is used when replaying a chance reset so upcoming
    /// draws diverge while preserving the exact position and identity of every card any player
    /// knows.
    #[cold]
    #[inline(never)]
    pub fn shuffle_unseen_libraries(&mut self) {
        let mut known = Bitboard::default();
        for seat in self.seated().in_seat_order() {
            known |= self.knowledge[seat.index()];
        }
        let mut rng = self.rng.shuffle;
        if self.shares_zones() {
            shuffle_unseen_pile::<L>(self.zones.library.list_mut(0), known, &mut rng);
        } else {
            for seat in self.seated().in_seat_order() {
                let pile = self.pile_of(seat);
                shuffle_unseen_pile::<L>(self.zones.library.list_mut(pile), known, &mut rng);
            }
        }
        self.rng.shuffle = rng;
    }
}

fn shuffle_unseen_pile<L: Layout>(
    slots: &mut [L::Slot],
    known: Bitboard<L::Slot>,
    rng: &mut crate::rng::SplitMix64,
) {
    let mut unseen: L::Queue<L::Slot, { Slot::SHARED_DECK_SLOTS }> = Default::default();
    for &slot in slots.iter() {
        if !known.contains(slot) {
            // A library holds at most `SHARED_DECK_SLOTS` cards in `Small` and grows in
            // `Large`, so pushing a subset of its slots cannot overflow.
            unseen
                .push(slot)
                .expect("a subset of library slots fits in a library queue");
        }
    }
    rng.shuffle(unseen.as_mut_slice());
    let mut next = 0;
    for slot in slots.iter_mut() {
        if !known.contains(*slot) {
            *slot = unseen.as_slice()[next];
            next += 1;
        }
    }
}
