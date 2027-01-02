//! The cards of merged and melded permanents, and those exiled face down together, in the memo
//! store.
//! Implements: none. Finds the cards that went somewhere together.

use super::{Kinds, Layout, Memo, State, Zone};
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::layout::{Number as _, Queue as _};
use crate::object::ObjectRef;

impl<L: Layout> State<L> {
    /// Whether any permanent is made of several cards now, a merged or melded one with a
    /// card under it ([`Memo::PartOf`]): one AND.
    #[inline]
    pub fn has_piles(&self) -> bool {
        self.memos.kinds.0 & Kinds::PART_OF != 0
    }

    /// `objects` with the other cards of each merged or melded permanent among them: what an
    /// instruction that moves them finds once they have moved (see [CR 713.8c]): "If an effect
    /// can find the new object that a melded permanent becomes as it leaves the battlefield, it
    /// finds both cards." The same holds of a merged permanent (see [CR 731.3c]): "it finds all
    /// of those objects." Read before the move. One AND while no permanent is made of several
    /// cards.
    ///
    /// [CR 713.8c]: https://yawgatog.com/resources/magic-rules/#R7138c
    /// [CR 731.3c]: https://yawgatog.com/resources/magic-rules/#R7313c
    #[inline]
    pub fn with_piles(&self, objects: Bitboard<L::Slot>) -> Bitboard<L::Slot> {
        if self.has_piles() {
            self.with_piles_now(objects)
        } else {
            objects
        }
    }

    /// The rare path of [`State::with_piles`], out of line.
    #[cold]
    #[inline(never)]
    fn with_piles_now(&self, objects: Bitboard<L::Slot>) -> Bitboard<L::Slot> {
        objects.fold(objects, |found, slot| {
            if self.object(slot).on_battlefield() {
                self.pile(slot)
                    .fold(found, |found, card| found | Bitboard::single(card))
            } else {
                found
            }
        })
    }

    /// The cards in exile that went there together from one merged or melded permanent,
    /// with the card in `slot` among them ([`Memo::LeftPileOf`]): `slot` alone for any
    /// other card. The permanent's own card is among them only while it is the object that
    /// went to exile ([`super::Link`]). One AND while no such card is in exile or a graveyard.
    #[inline]
    pub fn exiled_together(&self, slot: L::Slot) -> Bitboard<L::Slot> {
        if self.memos.kinds.0 & Kinds::LEFT_PILE == 0 {
            return Bitboard::single(slot);
        }
        self.exiled_together_now(slot)
    }

    /// `exiled`, cards in exile, with every card that went there together with one of them
    /// ([`State::exiled_together`]). One AND while no such card is in exile or a graveyard.
    #[inline]
    pub fn all_exiled_together(&self, exiled: Bitboard<L::Slot>) -> Bitboard<L::Slot> {
        if self.memos.kinds.0 & Kinds::LEFT_PILE == 0 {
            return exiled;
        }
        exiled.fold(Bitboard::EMPTY, |all, slot| {
            all | self.exiled_together_now(slot)
        })
    }

    /// The cards in `zone` (exile or a graveyard) that went there together from the merged or
    /// melded permanent `became` (the permanent's own object as it arrived in `zone`, even if it
    /// was a token that has since ceased to exist or a card that has since moved on). One AND
    /// while no such card is in exile or a graveyard.
    #[inline]
    pub fn pile_together_in(&self, became: ObjectRef<L>, zone: Zone) -> Bitboard<L::Slot> {
        if self.memos.kinds.0 & Kinds::LEFT_PILE == 0 {
            return Bitboard::EMPTY;
        }
        self.pile_together_in_now(became, zone)
    }

    /// The rare path of [`State::exiled_together`], out of line.
    #[cold]
    #[inline(never)]
    fn exiled_together_now(&self, slot: L::Slot) -> Bitboard<L::Slot> {
        if self.object(slot).zone != Zone::Exile {
            return Bitboard::single(slot);
        }
        Bitboard::single(slot) | self.pile_together_in_now(self.object_ref(slot), Zone::Exile)
    }

    /// The rare path of [`State::pile_together_in`], out of line.
    #[cold]
    #[inline(never)]
    fn pile_together_in_now(&self, became: ObjectRef<L>, zone: Zone) -> Bitboard<L::Slot> {
        if !matches!(zone, Zone::Exile | Zone::Graveyard) {
            return Bitboard::EMPTY;
        }
        let pile = self.memos.of(Kinds::LEFT_PILE);
        let leader = if self.is_current(became) && self.object(became.slot).zone == zone {
            pile.iter()
                .find_map(|e| {
                    if let Memo::LeftPileOf(leader) = e.memo
                        && e.slot == became.slot
                    {
                        Some(leader)
                    } else {
                        None
                    }
                })
                .unwrap_or_else(|| super::Link::to(became))
        } else {
            super::Link::to(became)
        };
        let mut together = Bitboard::EMPTY;
        if leader.is(self.object_ref(leader.slot)) && self.object(leader.slot).zone == zone {
            together.insert(leader.slot);
        }
        for e in pile {
            if e.memo == Memo::LeftPileOf(leader) && self.object(e.slot).zone == zone {
                together.insert(e.slot);
            }
        }
        together
    }

    /// The cards still in exile that were exiled face down in the same event as the card in
    /// `slot`, that card among them: the pile it was put in (see [CR 406.4]): "Face-down cards in
    /// exile should be kept in separate piles based on when they were exiled and how they were
    /// exiled." `slot` alone where nothing else was exiled with it. Only a game in which a
    /// player chooses among such piles keeps them ([`crate::table::Capability::ProcessesExiled`]).
    ///
    /// [CR 406.4]: https://yawgatog.com/resources/magic-rules/#R4064
    #[cold]
    #[inline(never)]
    pub fn exiled_face_down_with(&self, slot: L::Slot) -> Bitboard<L::Slot> {
        let first = (self.memos.of(Kinds::CONVOKED).iter()).find_map(|e| {
            if let Memo::ExiledFaceDownWith(first) = e.memo {
                (e.slot == slot).then_some(first)
            } else {
                None
            }
        });
        first.map_or(Bitboard::single(slot), |first| {
            (self.memos).remembering(Kinds::CONVOKED, Memo::ExiledFaceDownWith(first))
        })
    }

    /// The slot of the permanent that the card in `card` is part of: `card` itself, unless it is
    /// under a merged or melded permanent.
    #[inline]
    pub fn permanent_of(&self, card: L::Slot) -> L::Slot {
        let under = self.has_piles().then(|| {
            (self.memos.of(Kinds::PART_OF).iter()).find_map(|e| {
                if let Memo::PartOf(onto) = e.memo
                    && e.slot == card
                {
                    return Some(onto);
                }
                None
            })
        });
        under.flatten().unwrap_or(card)
    }

    /// The cards of the merged permanent in `slot` other than the one in its own slot, in the
    /// order they merged ([`Memo::PartOf`]): none for any other permanent. With no merged
    /// permanent in the game, one AND.
    #[inline]
    pub fn pile(&self, slot: L::Slot) -> impl Iterator<Item = L::Slot> + '_ {
        self.memos
            .of(Kinds::PART_OF)
            .iter()
            .filter(move |e| e.memo == Memo::PartOf(slot))
            .map(|e| e.slot)
    }

    /// Adds one to the times the permanent in `slot` has mutated ([`State::times_mutated`]).
    pub(crate) fn remember_mutated(&mut self, slot: L::Slot) -> Result<(), Full> {
        for e in self.memos.entries.as_mut_slice() {
            if e.slot == slot
                && let Memo::Mutated(times) = &mut e.memo
            {
                *times = times.checked_add(L::Count::ONE).ok_or_else(Full::here)?;
                return Ok(());
            }
        }
        self.remember(slot, Memo::Mutated(L::Count::ONE))
    }

    /// The number of times the permanent in `slot` has mutated: how many mutating creature
    /// spells have merged with it, over or under. The merged permanent stays the same object
    /// (see CR 731.2c), so the number goes on while it is on the battlefield, also while it is a
    /// copy of something else. Zero for a token that is a copy of it, and for a melded permanent
    /// that has not mutated. With no memo of its kind in the game, one AND.
    #[inline]
    pub fn times_mutated(&self, slot: L::Slot) -> L::Count {
        let times = |memo| {
            if let Memo::Mutated(times) = memo {
                Some(times)
            } else {
                None
            }
        };
        self.memos
            .find(Kinds::X, slot, times)
            .unwrap_or(L::Count::ZERO)
    }
}
