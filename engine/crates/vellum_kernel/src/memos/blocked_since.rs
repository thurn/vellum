//! Which creatures blocked or became blocked since each player's last upkeep
//! ([`vellum_card::Filter::BlockedOrBecameBlockedSinceYourLastUpkeep`]).
//!
//! Implements: none. The rules' combat module declares the blocks, and its turn module the upkeep.

use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::state::State;

use super::{Kinds, Memo};

impl<L: Layout> State<L> {
    /// Records that the creature in `slot` blocked or became blocked, for every player until that
    /// player's next upkeep ends.
    ///
    /// # Errors
    ///
    /// Returns [`Full`] when the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn remember_in_block_since_upkeep(&mut self, slot: L::Slot) -> Result<(), Full> {
        let all = self.players();
        for e in self.memos.entries.as_mut_slice() {
            if e.slot == slot
                && let Memo::InBlockSinceUpkeep(players) = &mut e.memo
            {
                *players = all;
                return Ok(());
            }
        }
        self.remember(slot, Memo::InBlockSinceUpkeep(all))
    }

    /// Records it ([`State::remember_in_block_since_upkeep`]) of each attacking creature that is a
    /// blocked creature now (see CR 509.1h). Called as blocks are declared and whenever an effect
    /// makes a creature blocked.
    ///
    /// # Errors
    ///
    /// Returns [`Full`] when the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn remember_blocked_since_upkeep(&mut self) -> Result<(), Full> {
        for i in 0..self.battlefield.len() {
            let slot = self.battlefield.as_slice()[i];
            if self.object(slot).is_blocked() {
                self.remember_in_block_since_upkeep(slot)?;
            }
        }
        Ok(())
    }

    /// Whether the creature in `slot` blocked or became blocked since `player`'s last upkeep.
    #[cold]
    #[inline(never)]
    pub fn in_block_since_upkeep(&self, slot: L::Slot, player: Seat) -> bool {
        (self.memos)
            .find(Kinds::USED_THIS_TURN, slot, |memo| {
                matches!(memo, Memo::InBlockSinceUpkeep(players) if players.contains(player))
                    .then_some(())
            })
            .is_some()
    }

    /// Forgets, as `player`'s upkeep ends, which creatures were in a block before it.
    #[cold]
    #[inline(never)]
    pub fn forget_blocks_before_upkeep(&mut self, player: Seat) {
        if self.memos.kinds.0 & Kinds::USED_THIS_TURN == 0 {
            return;
        }
        for e in self.memos.entries.as_mut_slice() {
            if let Memo::InBlockSinceUpkeep(players) = &mut e.memo {
                players.remove(player);
            }
        }
        let done = (self.memos)
            .end(|e| !matches!(e.memo, Memo::InBlockSinceUpkeep(players) if players.is_empty()));
        self.settle_ended(done);
    }
}
