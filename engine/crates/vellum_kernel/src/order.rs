//! The orders in which a set of objects is read, each asked of the state by name
//! (the crate's contract, "Sets and orders"). A [`Bitboard`] has none of its own: the
//! battlefield, a library and a graveyard keep theirs ([`State::battlefield`],
//! [`State::library_from_top`], [`State::graveyard`]), and the ones here put a set in order.
//!
//! Implements: CR 404.3

use vellum_card::{Condition, Filter, Node, Objects, Zone};

use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::ids::{Seat, Slot, SlotId};
use crate::layout::{Layout, Number as _, Queue};
use crate::state::{State, ZoneKey};
use crate::table::GameTable;

/// The room of [`State::hand_by_definition`]'s list: every card a player can own in
/// [`crate::Small`].
pub const HAND: usize = Slot::SHARED_DECK_SLOTS;

const _: () = assert!(Slot::DECK_SLOTS + crate::format::Format::MAX_SIDEBOARD <= HAND);

impl<L: Layout> State<L> {
    /// Objects in a player's library, top first
    /// (see [CR 401.2](https://yawgatog.com/resources/magic-rules/#R4012)): "Each library must
    /// be kept in a single face-down pile."
    #[inline]
    pub fn library_from_top(
        &self,
        player: Seat,
    ) -> impl DoubleEndedIterator<Item = L::Slot> + ExactSizeIterator + '_ {
        self.library(player).iter().rev().copied()
    }

    /// A player's library cards, top first. It skips tokens waiting for state-based actions,
    /// including spell copies represented by tokens in the engine.
    ///
    /// See [CR 111.6]: "A token isn't a card".
    /// See [CR 704.5e]: "If a copy of a spell is in a zone other than the stack, it ceases to
    /// exist."
    ///
    /// [CR 111.6]: https://yawgatog.com/resources/magic-rules/#R1116
    /// [CR 704.5e]: https://yawgatog.com/resources/magic-rules/#R7045e
    #[inline]
    pub fn library_cards_from_top(&self, player: Seat) -> impl Iterator<Item = L::Slot> + '_ {
        self.library_from_top(player)
            .filter(|&slot| self.card_behind(slot).is_some())
    }

    /// A player's library cards, bottom first. It skips tokens waiting for state-based actions,
    /// including spell copies represented by tokens in the engine (see CR 111.6, see CR 704.5e).
    #[inline]
    pub fn library_cards_from_bottom(&self, player: Seat) -> impl Iterator<Item = L::Slot> + '_ {
        self.library_from_top(player)
            .rev()
            .filter(|&slot| self.card_behind(slot).is_some())
    }

    /// The cards in a hand by definition key. Each card belongs to the owner of the hand,
    /// so a queue with room for every card they can own holds them all. See [CR 400.3]: "If an
    /// object would go to any library, graveyard, or hand other than its owner's, it goes to
    /// its owner's corresponding zone." In [`crate::Small`] a player owns at most the 100 cards
    /// of their deck's slots and the 15 of their sideboard, or in the shared-deck format, which
    /// has no sideboard, any of the shared deck's [`SlotId::SHARED_DECK_SLOTS`].
    ///
    /// [CR 400.3]: https://yawgatog.com/resources/magic-rules/#R4003
    pub fn hand_by_definition(&self, player: Seat) -> L::Queue<L::Slot, HAND> {
        let mut hand: L::Queue<L::Slot, HAND> = Default::default();
        for slot in self.zone(ZoneKey::Of(player, Zone::Hand)).iter() {
            if self.card_behind(slot).is_some() {
                hand.push_bounded(slot); // Every card the player can own, as above.
            }
        }
        crate::sorting::by_key(hand.as_mut_slice(), |&slot| self.definition(slot).key());
        hand
    }

    /// `objects` in an order that depends on the game alone: permanents in the order they
    /// entered the battlefield, then each library's cards top first, then the rest by name.
    /// Slots are no order at all: the deal and shuffles put cards in them at random
    /// (architecture §14). A batch moves in this order, so cards put into a graveyard
    /// together lie in it in an order no seed decides, which a cost that counts from the
    /// bottom of a graveyard sees
    /// (see [CR 404.2](https://yawgatog.com/resources/magic-rules/#R4042)): "Each graveyard is kept in
    /// a single face-up pile. A player can examine the cards in any graveyard at any time but
    /// normally can't change their order."
    pub fn in_game_order(
        &self,
        t: &GameTable,
        objects: Bitboard<L::Slot>,
    ) -> Result<L::Queue<L::Slot, 128>, Full> {
        let mut ordered: L::Queue<L::Slot, 128> = Default::default();
        if !objects.several() {
            for slot in objects.iter() {
                ordered.push(slot)?;
            }
            return Ok(ordered);
        }
        let mut rest = objects;
        if !(rest & self.in_zone(Zone::Battlefield)).is_empty() {
            for &slot in self.battlefield() {
                if rest.contains(slot) {
                    rest.remove(slot);
                    ordered.push(slot)?;
                }
            }
        }
        for player in self.players().in_seat_order() {
            if (rest & self.zone(ZoneKey::Of(player, Zone::Library))).is_empty() {
                continue;
            }
            for slot in self.library_from_top(player) {
                if rest.contains(slot) {
                    rest.remove(slot);
                    ordered.push(slot)?;
                }
            }
        }
        let first = ordered.as_slice().len();
        for slot in rest.iter() {
            ordered.push(slot)?;
        }
        // Copies of a card alike but for their slots are interchangeable wherever they go.
        if ordered.as_slice().len() - first > 1 {
            let named = &mut ordered.as_mut_slice()[first..];
            crate::sorting::by_key(named, |&slot| self.definition_name(t, slot));
        }
        Ok(ordered)
    }

    /// Arranges `ordered`, cards about to be put into graveyards together, first moved and so
    /// bottom first, as their owners would
    /// ([CR 404.3](https://yawgatog.com/resources/magic-rules/#R4043)): "If an effect or rule puts
    /// two or more cards into the same graveyard at the same time, the owner of those cards may
    /// arrange them in any order." No owner is asked. A card that counts the cards above it goes
    /// below the rest, which is the best place for it. A card that asks for one card directly above
    /// it goes right under one in the batch that passes, or on top of the batch where none does, so
    /// that a later one lands on it. The others keep their order. Only a game with such a card needs
    /// this
    /// ([`Capability::ArrangesGraveyard`](crate::table::Capability::ArrangesGraveyard)).
    #[cold]
    pub fn arrange_for_graveyard(&self, t: &GameTable, ordered: &mut [L::Slot]) {
        let mut below = 0;
        let mut under_one = Vec::new();
        for index in 0..ordered.len() {
            let slot = ordered[index];
            let (mut counts_above, mut directly) = (false, None);
            t.def(self.card_really_is(slot)).walk(&mut |node| {
                if let Node::Condition(&Condition::CardDirectlyAboveInGraveyard(
                    Objects::This,
                    filter,
                )) = node
                {
                    directly = Some(*filter);
                }
                counts_above |= matches!(
                    node,
                    Node::Condition(Condition::CardsAboveInGraveyard(Objects::This, ..))
                );
            });
            if counts_above {
                ordered[below..=index].rotate_right(1);
                below += 1;
            }
            if let Some(filter) = directly {
                under_one.push((slot, filter));
            }
        }
        for &(card, filter) in &under_one {
            self.put_under_one(t, ordered, card, filter, &under_one);
        }
    }

    /// Moves `card` right under a card of its owner's in `ordered` that `filter` passes and that
    /// has none of `waiting` under it yet, or on top where there is none. `ordered` is bottom first.
    #[cold]
    fn put_under_one(
        &self,
        t: &GameTable,
        ordered: &mut [L::Slot],
        card: L::Slot,
        filter: Filter,
        waiting: &[(L::Slot, Filter)],
    ) {
        let Some(from) = ordered.iter().position(|&slot| slot == card) else {
            return;
        };
        let waits = |slot: L::Slot| waiting.iter().any(|&(other, _)| other == slot);
        let passes = |slot: L::Slot| {
            let types = t.def(self.card_really_is(slot)).faces[0].types;
            matches!(filter, Filter::Types(wanted) if types.intersects(wanted))
        };
        let above = (0..ordered.len()).find(|&at| {
            let slot = ordered[at];
            slot != card
                && self.object(slot).owner() == self.object(card).owner()
                && passes(slot)
                && (at == 0 || ordered[at - 1] == card || !waits(ordered[at - 1]))
        });
        match above {
            Some(at) if at > from => ordered[from..at].rotate_left(1),
            Some(at) => ordered[at..=from].rotate_right(1),
            None => ordered[from..].rotate_left(1),
        }
    }

    /// The first `count` of the permanents `members`, the sources of one class of a mana
    /// payment, by definition and, within a definition, the tapped ones first and then in the
    /// order they entered the battlefield. Only a source that is sacrificed for its mana can be
    /// tapped already, and giving that one up keeps an untapped creature free to block. Copies of one definition can differ (one is enchanted, or is a creature
    /// that could still attack), so which copy is tapped is decided by the game and never by
    /// the slots the deal put them in. See [CR 601.2g]: "If the total cost includes a mana
    /// payment, the player then has a chance to activate mana abilities".
    ///
    /// [CR 601.2g]: https://yawgatog.com/resources/magic-rules/#R6012g
    pub fn mana_payment_sources(
        &self,
        members: Bitboard<L::Slot>,
        count: u8,
    ) -> Result<L::Queue<L::Slot, 64>, Full> {
        let mut sources: L::Queue<L::Slot, 64> = Default::default();
        for slot in members.iter() {
            debug_assert!(
                self.object(slot).on_battlefield(),
                "a source is a permanent"
            );
            sources.push(slot)?;
        }
        if sources.len() > 1 {
            // A permanent's place in the battlefield list is unique, so no two keys tie. Prefer
            // sources without counters so a plain Treasure is sacrificed before one with counters.
            crate::sorting::by_key(sources.as_mut_slice(), |&slot| {
                (
                    self.definition(slot).key(),
                    !self.object(slot).is_tapped(),
                    !self.counters(slot).total().is_zero(),
                    self.object(slot).battlefield_index,
                )
            });
        }
        let target = usize::from(count);
        if self.has_stacks() {
            let mut expanded: L::Queue<L::Slot, 64> = Default::default();
            for &slot in sources.as_slice() {
                let mult = usize::try_from(self.multiplicity(slot)).unwrap_or(usize::MAX);
                let take = mult.min(target.saturating_sub(expanded.len()));
                for _ in 0..take {
                    expanded.push(slot)?;
                }
                if expanded.len() >= target {
                    break;
                }
            }
            return Ok(expanded);
        }
        while sources.len() > target {
            sources.pop();
        }
        Ok(sources)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::Sink;
    use crate::ids::{Slot, SlotId};
    use crate::layout::Small;
    use crate::profile::Profile;
    use crate::zone::Place;

    /// Two copies of one source: the payment taps the one that entered the battlefield first,
    /// whichever slot the deal put it in.
    #[test]
    fn a_payment_taps_copies_in_battlefield_order() {
        let mut s = State::<Small>::empty(Profile::EXACT);
        let (low, high) = (
            Slot::try_from_index(0).unwrap(),
            Slot::try_from_index(1).unwrap(),
        );
        assert_eq!(s.definition(low).key(), s.definition(high).key());
        for slot in [high, low] {
            s.move_object(&mut Sink::off(), slot, Zone::Battlefield, Place::Top)
                .unwrap();
        }
        let members = Bitboard::single(low) | Bitboard::single(high);
        assert_eq!(
            s.mana_payment_sources(members, 1).unwrap().as_slice(),
            [high]
        );
        assert_eq!(
            s.mana_payment_sources(members, 2).unwrap().as_slice(),
            [high, low]
        );
    }
}
