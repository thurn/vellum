//! The sacrifices that players owe for permanents they have just put onto the battlefield
//! ([`Memo::OwesSacrifice`]).
//!
//! Implements: none. Stores what the replacement effects of entering permanents leave to do.

use super::{Kinds, Memo};
use crate::fixed::Full;
use crate::layout::{Layout, Queue as _};
use crate::state::State;

/// Permanents a player still has to sacrifice for one they put onto the battlefield.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Owed<L: Layout> {
    /// The permanent put onto the battlefield.
    pub entered: L::Slot,
    /// The card whose replacement effect says what is sacrificed.
    pub card: L::Card,
    /// How many times.
    pub times: L::Count,
}

impl<L: Layout> State<L> {
    /// Notes that whoever put the permanent in `slot` onto the battlefield owes `times` sacrifices
    /// for it under a replacement effect of `card`.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn owe_sacrifice(
        &mut self,
        slot: L::Slot,
        card: L::Card,
        times: L::Count,
    ) -> Result<(), Full> {
        self.remember(slot, Memo::OwesSacrifice(card, times))
    }

    /// Whether something waits for a run that can stop at a question: a card that returns from exile
    /// ([`State::returning`]) or, in a game where `may_owe` says so, a sacrifice owed. One AND while
    /// no object has a mark, so the table is not asked then.
    #[inline]
    pub fn awaits_run(&self, may_owe: impl FnOnce() -> bool) -> bool {
        self.memos.kinds.0 & Kinds::SOLVED != 0
            && (!self.returning().is_empty() || may_owe() && self.owes_sacrifices())
    }

    /// Whether a player owes a sacrifice for a permanent they put onto the battlefield.
    #[inline]
    pub fn owes_sacrifices(&self) -> bool {
        self.memos.kinds.0 & Kinds::SOLVED != 0
            && (self.memos.entries.as_slice().iter())
                .any(|e| matches!(e.memo, Memo::OwesSacrifice(..)))
    }

    /// The sacrifices owed, in the order the permanents entered, which are owed no longer.
    #[cold]
    #[inline(never)]
    pub fn take_owed_sacrifices(&mut self) -> Vec<Owed<L>> {
        let owed = (self.memos.entries.as_slice().iter())
            .filter_map(|e| {
                let Memo::OwesSacrifice(card, times) = e.memo else {
                    return None;
                };
                Some(Owed {
                    entered: e.slot,
                    card,
                    times,
                })
            })
            .collect();
        let done = (self.memos).end(|e| !matches!(e.memo, Memo::OwesSacrifice(..)));
        self.settle_ended(done);
        owed
    }

    /// Has the card in `slot`, just drawn into its owner's hand, be the last one they drew this turn
    /// ([`Memo::LastDrawn`]), and no other card of theirs.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn remember_last_drawn(&mut self, slot: L::Slot) -> Result<(), Full> {
        let theirs = self.last_drawn() & self.hand_with(slot);
        let done =
            (self.memos).end(|e| !(matches!(e.memo, Memo::LastDrawn) && theirs.contains(e.slot)));
        self.settle_ended(done);
        self.remember(slot, Memo::LastDrawn)
    }

    /// Each card in a hand that is the last one its owner drew this turn. With no such card in the
    /// game, one AND.
    #[inline]
    pub fn last_drawn(&self) -> crate::bitboard::Bitboard<L::Slot> {
        if self.memos.kinds.0 & Kinds::DRAWN == 0 {
            return crate::bitboard::Bitboard::EMPTY;
        }
        self.memos.remembering(Kinds::DRAWN, Memo::LastDrawn)
    }

    /// The cards of the hand that holds the card in `slot`.
    fn hand_with(&self, slot: L::Slot) -> crate::bitboard::Bitboard<L::Slot> {
        self.object(slot)
            .owner()
            .map_or_else(Default::default, |owner| {
                self.zone(crate::state::ZoneKey::Of(owner, crate::state::Zone::Hand))
            })
    }
}
