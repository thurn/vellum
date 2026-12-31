//! The declaration of blockers of a team whose players block together (see [CR 805.10d]), one player
//! after another.
//!
//! The board of the player who declares now has the creatures of the whole team. Those of teammates
//! who have declared can block nothing more, and those of teammates who haven't are free to complete
//! what is declared, so a pick is offered when the team as a whole can still make a legal
//! declaration of it.
//!
//! [CR 805.10d]: https://yawgatog.com/resources/magic-rules/#R80510d
//!
//! Implements: none. Blocker search helper for `combat::requirements`.

use super::BlockBoard;
use crate::PlayerSet;
use crate::combat::defenders;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

impl<L: Layout> BlockBoard<L> {
    /// Adds no more blocks by the creatures of `done`, teammates who have declared.
    #[cold]
    #[inline(never)]
    pub(super) fn close(&mut self, s: &State<L>, done: PlayerSet) {
        let done = done.intersection(self.players);
        let theirs = (s.battlefield().iter()).filter(|&&slot| done.contains(s.controller(slot)));
        self.barred
            .extend(theirs.map(|&slot| (slot, self.attackers)));
    }

    /// Whether the creature in `slot` is a teammate's who has declared.
    pub(super) fn is_closed(&self, slot: L::Slot) -> bool {
        self.players.count() > 1
            && (self.barred.iter())
                .any(|&(barred, attackers)| barred == slot && attackers == self.attackers)
    }

    /// The board that the player who declares now leaves to the teammates who haven't, or `None` if
    /// they are the last of their team.
    pub(super) fn left_to_teammates(&self, s: &State<L>) -> Option<Self> {
        let done = defenders::done(s).union(PlayerSet::only(self.player));
        if self.players.without_all(done).is_empty() {
            return None;
        }
        let mut board = self.clone();
        board.close(s, PlayerSet::only(self.player));
        Some(board)
    }

    /// Whether the player who declares now may finish: what the team has declared is legal and obeys
    /// `goal` requirements, or the teammates who haven't declared can add blocks that make it so.
    #[cold]
    #[inline(never)]
    pub(super) fn can_be_completed(&self, s: &State<L>, t: &GameTable, goal: u32) -> bool {
        match self.left_to_teammates(s) {
            None => self.can_finish(s, t, goal),
            Some(board) => {
                let most = board.completions(s, t)(None, Some(goal));
                most.is_some_and(|most| most >= goal)
            }
        }
    }
}
