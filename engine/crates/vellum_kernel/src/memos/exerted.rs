//! Who exerted a permanent and has yet to reach the untap step it won't untap in: the first such
//! player in its marks ([`ObjectMarks::EXERTED`]), and each later one in a memo of its own
//! ([`Memo::AlsoExertedBy`]).
//!
//! Implements: none. Stores the exertions that the rules for exert write and read.

use super::{Full, Kinds, Layout, Memo, ObjectMarks, Queue, Remembered, Seat, State};
use crate::player_set::PlayerSet;

impl<L: Layout> State<L> {
    /// Has the permanent in `slot` remember that `player` exerted it (see CR 701.43a), beside any
    /// other player whose exertion still waits for an untap step. A player whose own exertion
    /// still waits adds nothing, for both expire in one step (see CR 701.43b).
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    pub fn exert(&mut self, slot: L::Slot, player: Seat) -> Result<(), Full> {
        if self.marks(slot).exerter().is_none() {
            self.mark(slot, ObjectMarks::exerted_by(player))
        } else if self.exerters(slot).contains(player) {
            Ok(())
        } else {
            self.remember(slot, Memo::AlsoExertedBy(player))
        }
    }

    /// The players who exerted the permanent in `slot` and whose next untap step is still to come.
    pub fn exerters(&self, slot: L::Slot) -> PlayerSet {
        match self.marks(slot).exerter() {
            Some(first) => self.later_exerters(slot).union(PlayerSet::only(first)),
            None => PlayerSet::NOBODY,
        }
    }

    /// The [`State::exerters`] of the permanent in `slot` but the one its marks name. With one
    /// exerter for each permanent in the game, one AND.
    pub fn later_exerters(&self, slot: L::Slot) -> PlayerSet {
        let by = |e: &Remembered<L>| {
            if let Memo::AlsoExertedBy(by) = e.memo
                && e.slot == slot
            {
                Some(by)
            } else {
                None
            }
        };
        PlayerSet::of((self.memos.of(Kinds::CONTROLLED_BY).iter()).filter_map(by))
    }

    /// Ends the exertions of the permanent in `slot` by the players of `ended`, whose untap step
    /// this is, and leaves every other player's.
    pub fn end_exertions(&mut self, slot: L::Slot, ended: PlayerSet) {
        let Some(first) = self.marks(slot).exerter() else {
            return;
        };
        let later = self.later_exerters(slot).without_all(ended);
        // The marks name an exerter for as long as there is one.
        let first = if ended.contains(first) {
            later.in_seat_order().next()
        } else {
            Some(first)
        };
        match first {
            None => self.unmark(slot, ObjectMarks::EXERT),
            Some(first) => {
                for e in self.memos.entries.as_mut_slice() {
                    if e.slot == slot
                        && let Memo::Marks(had) = e.memo
                    {
                        let others = had.minus(ObjectMarks::EXERT);
                        e.memo = Memo::Marks(others.union(ObjectMarks::exerted_by(first)));
                    }
                }
            }
        }
        if self.memos.kinds.0 & Kinds::CONTROLLED_BY != 0 {
            let done = self.memos.end(|e| {
                !(e.slot == slot
                    && matches!(e.memo, Memo::AlsoExertedBy(by)
                        if ended.contains(by) || first == Some(by)))
            });
            self.settle_ended(done);
        }
    }
}
