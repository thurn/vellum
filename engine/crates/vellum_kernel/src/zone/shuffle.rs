//! The library shuffle that sets selected cards aside and places them on top.
//!
//! Implements: none. The rules for shuffling belong to the rules crate.

use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::ids::{Seat, Slot, SlotId as _};
use crate::layout::{Layout, PileCards, Piles, Queue};
use crate::state::{State, Zone, ZoneKey};

impl<L: Layout> State<L> {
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
