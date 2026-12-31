//! What a card asks of the cards exiled with an object by name and by order: "a land with the same
//! name as the exiled card" and "the last creature card exiled with it".
//!
//! Implements: none. Reads the links that [`super::Link`] keeps.

use super::{Kinds, Memo, MemosOf};
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::state::State;
use crate::table::GameTable;

impl<L: Layout> MemosOf<'_, L> {
    /// The tokens on the board that were created for this card as it was exiled
    /// ([`Memo::ExiledFor`]).
    pub fn exiled_for(&self) -> impl Iterator<Item = L::Slot> + '_ {
        self.iter().filter_map(|memo| {
            let Memo::ExiledFor(link) = memo else {
                return None;
            };
            link.is(self.state.object_ref(link.slot))
                .then_some(link.slot)
        })
    }
}

impl<L: Layout> MemosOf<'_, L> {
    /// The permanent this card in exile is encoded on ([`Memo::EncodedOn`]), while it is still on
    /// the battlefield.
    pub fn encoded_on(&self) -> Option<L::Slot> {
        self.iter().find_map(|memo| {
            let Memo::EncodedOn(link) = memo else {
                return None;
            };
            link.is(self.state.object_ref(link.slot))
                .then_some(link.slot)
        })
    }

    /// The permanent this card in exile haunts ([`Memo::Haunts`]), while it is still on the
    /// battlefield.
    pub fn haunts(&self) -> Option<L::Slot> {
        self.iter().find_map(|memo| {
            let Memo::Haunts(link) = memo else {
                return None;
            };
            link.is(self.state.object_ref(link.slot))
                .then_some(link.slot)
        })
    }
}

impl<L: Layout> State<L> {
    /// The cards in exile currently encoded on a permanent on the battlefield, with their host
    /// and the timestamp at which they were encoded (see [CR 702.99a]
    /// and see [CR 613.7a]). With no card exiled with another, one AND.
    ///
    /// [CR 702.99a]: https://yawgatog.com/resources/magic-rules/#R70299a
    /// [CR 613.7a]: https://yawgatog.com/resources/magic-rules/#R6137a
    #[inline]
    pub fn encoded(&self) -> impl Iterator<Item = (L::Slot, L::Slot, u16)> + '_ {
        self.memos.of(Kinds::EXILED_WITH).iter().filter_map(|e| {
            let Memo::EncodedOn(link) = e.memo else {
                return None;
            };
            (link.is(self.object_ref(link.slot)) && self.object(link.slot).on_battlefield())
                .then(|| (e.slot, link.slot, self.object(e.slot).timestamp))
        })
    }

    /// The cards in exile currently encoded on a battlefield permanent, whose timestamps layer 6
    /// compares ([`State::encoded`]).
    #[inline]
    pub(crate) fn encoded_cards(&self) -> Bitboard<L::Slot> {
        let mut cards = Bitboard::EMPTY;
        for (card, _, _) in self.encoded() {
            cards.insert(card);
        }
        for (card, _, _) in self.exiled_combat_casts() {
            cards.insert(card);
        }
        cards
    }

    /// [`State::named_as_exiled_with`] the object `x` stands for
    /// ([`crate::filter::object_as_x`]), as a target's "with the same name as a card exiled with
    /// this creature" reads its source. The source may have left, sacrificed to pay for the
    /// ability, and its cards stay exiled with it (see [CR 608.2h]): "if it's no longer in that
    /// zone, ... the effect uses the object's last known information." With no source, `x` is 0
    /// and nothing passes.
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    #[cold]
    #[inline(never)]
    pub(crate) fn named_as_exiled_with_x(&self, t: &GameTable, slot: L::Slot, x: u32) -> bool {
        let names = self.names_of(t, slot);
        self.linked_object(x).is_some_and(|source| {
            self.exiled_with(t, source)
                .any(|card| crate::filter::same_name(names, self.names_of(t, card)))
        })
    }

    /// Whether the object in `slot` has a name in common with a card exiled with the object in
    /// `source` (see CR 201.2a and see CR 607.2a).
    #[cold]
    #[inline(never)]
    pub fn named_as_exiled_with(&self, t: &GameTable, slot: L::Slot, source: L::Slot) -> bool {
        let names = self.names_of(t, slot);
        self.exiled_with(t, self.object_ref(source))
            .any(|card| crate::filter::same_name(names, self.names_of(t, card)))
    }

    /// Has each of `cards`, cards in exile that an ability of `card` has just exiled, remember
    /// `card` ([`Memo::ExiledByAbilityOf`]), so that the abilities that the exiling object has from
    /// other cards do not refer to it ([`State::referred_to`]).
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn note_exiling_card(
        &mut self,
        t: &GameTable,
        cards: Bitboard<L::Slot>,
        card: L::Card,
    ) -> Result<(), Full> {
        let by = Memo::ExiledByAbilityOf(card);
        let noted = (self.memos).remembering(Kinds::EXILED_WITH, by);
        for &slot in self.in_game_order(t, cards & !noted)?.iter() {
            self.remember(slot, by)?;
        }
        Ok(())
    }

    /// Those of `linked`, cards exiled with an object, that no other card's ability exiled. A card
    /// that does not say which ability exiled it is one of them.
    #[cold]
    #[inline(never)]
    pub(super) fn exiled_by_card(
        &self,
        card: L::Card,
        linked: Bitboard<L::Slot>,
    ) -> Bitboard<L::Slot> {
        let (mut own, mut others) = (Bitboard::EMPTY, Bitboard::EMPTY);
        for e in self.memos.of(Kinds::EXILED_WITH) {
            if let Memo::ExiledByAbilityOf(by) = e.memo {
                if by == card {
                    own.insert(e.slot);
                } else {
                    others.insert(e.slot);
                }
            }
        }
        linked & (own | !others)
    }

    /// The card of the owner's that the card in `slot` was exiled for before the game
    /// ([`Memo::ExiledBeforeShuffle`]), if it was.
    pub fn exiled_before_shuffle(&self, slot: L::Slot) -> Option<L::Card> {
        self.memos.find(Kinds::EXILED_WITH, slot, |memo| {
            if let Memo::ExiledBeforeShuffle(card) = memo {
                Some(card)
            } else {
                None
            }
        })
    }

    /// Whether `you` exiled the card in `slot` before the game for a card named `name`
    /// ([`vellum_card::Filter::ExiledWithCardsNamed`]).
    #[cold]
    pub(crate) fn exiled_with_cards_named(
        &self,
        t: &GameTable,
        slot: L::Slot,
        you: Seat,
        name: &str,
    ) -> bool {
        self.object(slot).owner() == Some(you)
            && (self.exiled_before_shuffle(slot)).is_some_and(|card| t.def(card).name == name)
    }

    /// The cards whose abilities exiled the card in `slot` ([`Memo::ExiledByAbilityOf`]).
    pub fn exiling_cards(&self, slot: L::Slot) -> impl Iterator<Item = L::Card> + '_ {
        (self.memos.of(Kinds::EXILED_WITH).iter()).filter_map(move |e| {
            if let Memo::ExiledByAbilityOf(card) = e.memo {
                (e.slot == slot).then_some(card)
            } else {
                None
            }
        })
    }

    /// The one of `cards`, cards in exile, that was linked to the object that exiled it last.
    #[cold]
    #[inline(never)]
    pub(crate) fn last_linked(&self, cards: Bitboard<L::Slot>) -> Option<L::Slot> {
        let kinds = Kinds::EXILED_WITH | Kinds::EXILED_UNTIL;
        (self.memos.of(kinds).iter().rev())
            .find(|e| {
                cards.contains(e.slot)
                    && matches!(e.memo, Memo::ExiledWith(_) | Memo::ExiledUntil(_))
            })
            .map(|e| e.slot)
    }

    /// The cards in exile currently linked to a permanent on the battlefield for a granted
    /// combat-damage copy-and-cast trigger ([`Memo::ExiledCombatCast`]), with their host and the
    /// timestamp at which the grant took effect (see CR 607.2a and see CR 613.7a).
    #[inline]
    pub fn exiled_combat_casts(&self) -> impl Iterator<Item = (L::Slot, L::Slot, u16)> + '_ {
        self.memos.of(Kinds::EXILED_WITH).iter().filter_map(|e| {
            let Memo::ExiledCombatCast(link) = e.memo else {
                return None;
            };
            (link.is(self.object_ref(link.slot)) && self.object(link.slot).on_battlefield())
                .then(|| (e.slot, link.slot, self.object(e.slot).timestamp))
        })
    }
}
