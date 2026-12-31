//! Which permanents entered the battlefield since a player's last turn ended.
//!
//! Implements: none. Stores a fact about permanents that a filter reads.

use super::{Kinds, Memo};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::player_set::PlayerSet;
use crate::state::State;

impl<L: Layout> State<L> {
    /// Has the permanent in `slot`, which just entered, remember that no player has ended a turn
    /// since ([`Memo::EnteredSinceTurnOf`]). Only in a game with
    /// [`crate::Capability::ReadsEntriesSinceTurn`].
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn note_entered(&mut self, slot: L::Slot) -> Result<(), Full> {
        self.remember(slot, Memo::EnteredSinceTurnOf(self.players()))
    }

    /// Whether the permanent in `slot` entered since `player`'s last turn ended, or at any time
    /// in a game in which they have ended no turn. A permanent that left and returned entered
    /// anew (see CR 400.7), and one that a position was set up with never entered. With no memo of the kind
    /// in the game, one AND.
    #[inline]
    pub fn entered_since_turn_of(&self, slot: L::Slot, player: Seat) -> bool {
        (self.memos)
            .find(Kinds::USED_THIS_TURN, slot, |memo| {
                if let Memo::EnteredSinceTurnOf(players) = memo {
                    Some(players)
                } else {
                    None
                }
            })
            .is_some_and(|players| players.contains(player))
    }

    /// Takes the players of `team`, whose turn ended, from the players of each
    /// [`Memo::EnteredSinceTurnOf`], and ends the memos that name nobody still in the game.
    #[cold]
    #[inline(never)]
    pub(crate) fn note_turn_ended(&mut self, team: PlayerSet) {
        let waiting = self.players().without_all(team);
        for e in self.memos.entries.as_mut_slice() {
            if let Memo::EnteredSinceTurnOf(players) = &mut e.memo {
                *players = players.filter(|p| waiting.contains(p));
            }
        }
        let done = self
            .memos
            .end(|e| e.memo != Memo::EnteredSinceTurnOf(PlayerSet::NOBODY));
        self.settle_ended(done);
    }
}
