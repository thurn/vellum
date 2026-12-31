//! What waits for a permanent to leave the battlefield: the cards exiled until it does
//! ([`Memo::ExiledUntil`]) and the permanents phased out until it does, or until a player rolls a
//! number while visiting Attractions ([`Memo::PhasedOutUntilRoll`]).
//!
//! Implements: none. Reads and ends the memos that name the permanent.

use super::{Kinds, Link, LinkKind, Memo};
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::object::ObjectRef;
use crate::reference::{CardIn, Exile};
use crate::state::State;

impl<L: Layout> State<L> {
    /// The cards exiled until the permanent in `source` leaves the battlefield
    /// (see [CR 610.3](https://yawgatog.com/resources/magic-rules/#R6103)): those exiled until
    /// the object in the slot now, never an earlier one ([`Link`]). With no card in the game
    /// exiled this way, one AND.
    #[inline]
    pub fn exiled_until(&self, source: L::Slot) -> Bitboard<L::Slot> {
        if self.memos.kinds.0 & Kinds::EXILED_UNTIL == 0 {
            return Bitboard::EMPTY;
        }
        let until = Memo::ExiledUntil(Link::to(self.object_ref(source)));
        self.memos.remembering(Kinds::EXILED_UNTIL, until)
    }

    /// What waits for the permanent in `source` to leave the battlefield: the cards exiled until
    /// it does ([`State::exiled_until`]) and the permanents phased out until it does
    /// ([`Memo::PhasedOutUntil`]). With nothing in the game that waits so, one AND.
    #[inline]
    pub fn waiting_for(&self, source: L::Slot) -> Bitboard<L::Slot> {
        if self.memos.kinds.0 & Kinds::EXILED_UNTIL == 0 {
            return Bitboard::EMPTY;
        }
        let link = Link::to(self.object_ref(source));
        let until =
            |memo| matches!(memo, Memo::ExiledUntil(by) | Memo::PhasedOutUntil(by) if by == link);
        (self.memos.of(Kinds::EXILED_UNTIL).iter())
            .filter(|e| until(e.memo))
            .map(|e| e.slot)
            .collect()
    }

    /// The permanents phased out until another leaves the battlefield ([`Memo::PhasedOutUntil`]) or
    /// until a roll ([`Memo::PhasedOutUntilRoll`]), which no untap step phases in. With nothing in the game that waits so, one AND.
    #[inline]
    pub fn phased_out_until_any(&self) -> Bitboard<L::Slot> {
        if self.memos.kinds.0 & Kinds::EXILED_UNTIL == 0 {
            return Bitboard::EMPTY;
        }
        (self.memos.of(Kinds::EXILED_UNTIL).iter())
            .filter(|e| {
                matches!(
                    e.memo,
                    Memo::PhasedOutUntil(_) | Memo::PhasedOutUntilRoll(..)
                )
            })
            .map(|e| e.slot)
            .collect()
    }

    /// The permanents phased out until `player` rolls some number or less while rolling to visit their
    /// Attractions ([`Memo::PhasedOutUntilRoll`]), of those whose number is `result` or greater. With
    /// nothing in the game that waits so, one AND.
    pub fn phased_out_until_roll(&self, player: Seat, result: i64) -> Bitboard<L::Slot> {
        if self.memos.kinds.0 & Kinds::EXILED_UNTIL == 0 {
            return Bitboard::EMPTY;
        }
        (self.memos.of(Kinds::EXILED_UNTIL).iter())
            .filter(|e| {
                matches!(e.memo, Memo::PhasedOutUntilRoll(roller, most)
                    if roller == player && result <= i64::from(most))
            })
            .map(|e| e.slot)
            .collect()
    }

    /// Has the permanent in `slot` remember that an ability of `source` phased it out
    /// ([`Memo::PhasedOutWith`]). Remembering it again does nothing more.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn note_phased_out_with(
        &mut self,
        slot: L::Slot,
        source: ObjectRef<L>,
    ) -> Result<(), Full> {
        let kind = LinkKind::PhasedOutWith;
        if self.linked(kind, source).contains(slot) {
            return Ok(());
        }
        self.remember(slot, Memo::linked(kind, source))
    }

    /// Whether an ability of the object that `x` stands for ([`crate::filter::object_as_x`]) phased out
    /// the permanent in `slot`.
    pub(crate) fn was_phased_out_with(&self, slot: L::Slot, x: u32) -> bool {
        Link::of_x(x).is_some_and(|source| {
            (self.memos).has(
                LinkKind::PhasedOutWith.kinds(),
                slot,
                Memo::PhasedOutWith(source),
            )
        })
    }

    /// Every card exiled until some permanent leaves the battlefield ([`State::exiled_until`]).
    /// With no card in the game exiled this way, one AND.
    #[inline]
    pub fn exiled_until_any(&self) -> Bitboard<L::Slot> {
        if self.memos.kinds.0 & Kinds::EXILED_UNTIL == 0 {
            return Bitboard::EMPTY;
        }
        self.all_exiled_until()
    }

    /// [`State::exiled_until_any`], once some card is exiled this way.
    #[cold]
    #[inline(never)]
    fn all_exiled_until(&self) -> Bitboard<L::Slot> {
        (self.memos.of(Kinds::EXILED_UNTIL).iter())
            .filter(|e| matches!(e.memo, Memo::ExiledUntil(_)))
            .map(|e| e.slot)
            .collect()
    }

    /// Ends `card`'s memo of what it was exiled until, if it has one: the card
    /// stays in exile as that permanent leaves, as an Aura with nothing it could enchant does
    /// (see [CR 303.4g](https://yawgatog.com/resources/magic-rules/#R3034g)): "If an Aura is
    /// entering the battlefield and there is no legal object or player for it to enchant, the
    /// Aura remains in its current zone". It is exiled until nothing any more.
    #[cold]
    #[inline(never)]
    pub fn end_exiled_until(&mut self, card: CardIn<Exile, L>) {
        let slot = card.slot();
        let done = self
            .memos
            .end(|e| !(e.slot == slot && matches!(e.memo, Memo::ExiledUntil(_))));
        self.settle_ended(done);
    }

    /// The player under whose control the phased-out permanent in `slot` phased out, if the
    /// permanent remembers it, as it does of any but its base controller ([`Memo::PhasedOutUnder`]). With no permanent in the game that
    /// remembers one, one AND.
    #[inline]
    pub fn phased_out_under(&self, slot: L::Slot) -> Option<Seat> {
        let under = |memo| {
            if let Memo::PhasedOutUnder(p) = memo {
                Some(p)
            } else {
                None
            }
        };
        self.memos.find(Kinds::PHASED_OUT_UNDER, slot, under)
    }

    /// The phased-out permanents that are tapped as they phase in ([`Memo::PhasesInTapped`]). With
    /// nothing in the game that waits for another permanent to leave, one AND.
    #[inline]
    pub(crate) fn phases_in_tapped(&self) -> Bitboard<L::Slot> {
        if self.memos.kinds.0 & Kinds::EXILED_UNTIL == 0 {
            return Bitboard::EMPTY;
        }
        (self.memos.of(Kinds::EXILED_UNTIL).iter())
            .filter(|e| matches!(e.memo, Memo::PhasesInTapped))
            .map(|e| e.slot)
            .collect()
    }

    /// Ends the [`Memo::PhasedOutUntil`], [`Memo::PhasedOutUntilRoll`] and [`Memo::PhasesInTapped`] of the permanents in `slots` as they phase in, or as what
    /// they waited for leaves while they can't.
    pub fn forget_phased_out_until(&mut self, slots: Bitboard<L::Slot>) {
        if self.memos.kinds.0 & Kinds::EXILED_UNTIL != 0 {
            let done = self.memos.end(|e| {
                !(matches!(
                    e.memo,
                    Memo::PhasedOutUntil(_) | Memo::PhasedOutUntilRoll(..) | Memo::PhasesInTapped
                ) && slots.contains(e.slot))
            });
            self.settle_ended(done);
        }
    }

    /// Ends the [`Memo::PhasedOutUnder`] of the permanents in `slots` as they phase in.
    pub(crate) fn forget_phased_out_under(&mut self, slots: Bitboard<L::Slot>) {
        if self.memos.kinds.0 & Kinds::PHASED_OUT_UNDER != 0 {
            let done = self
                .memos
                .end(|e| !(matches!(e.memo, Memo::PhasedOutUnder(_)) && slots.contains(e.slot)));
            self.settle_ended(done);
        }
    }
}
