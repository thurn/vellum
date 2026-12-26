//! How many times a permanent attacked this turn, and which players it attacked: "for each time it
//! has attacked this turn", "each player this creature attacked this turn".
//!
//! Implements: none. Stores what the combat rules of `vellum_rules` note of each declared attacker.

use super::{Kinds, Memo};
use crate::PlayerSet;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _, Queue as _};
use crate::state::State;

impl<L: Layout> State<L> {
    /// Counts one more attack of the permanent in `slot` this turn ([`Memo::Attacks`]), as it is
    /// declared as an attacker. The layer results are then stale.
    ///
    /// # Errors
    ///
    /// The number or the memo store is full.
    #[cold]
    #[inline(never)]
    pub fn count_attack(&mut self, slot: L::Slot) -> Result<(), Full> {
        for e in self.memos.entries.as_mut_slice() {
            if e.slot == slot
                && let Memo::Attacks(_, times) = &mut e.memo
            {
                *times = times.checked_add(L::Count::ONE).ok_or_else(Full::here)?;
                self.flags.derived_dirty = true;
                return Ok(());
            }
        }
        self.remember(slot, Memo::Attacks(PlayerSet::NOBODY, L::Count::ONE))
    }

    /// Has the permanent in `slot`, whose attack was counted ([`State::count_attack`]), remember
    /// that it attacked `player` this turn.
    #[cold]
    #[inline(never)]
    pub fn note_player_attacked(&mut self, slot: L::Slot, player: Seat) {
        for e in self.memos.entries.as_mut_slice() {
            if e.slot == slot
                && let Memo::Attacks(players, _) = &mut e.memo
            {
                players.insert(player);
            }
        }
    }

    /// The players the permanent in `slot` attacked this turn and how many times it attacked. With
    /// no memo of the turn in the game, one AND.
    #[inline]
    fn attacks(&self, slot: L::Slot) -> Option<(PlayerSet, L::Count)> {
        self.memos.find(Kinds::USED_THIS_TURN, slot, |memo| {
            if let Memo::Attacks(players, times) = memo {
                Some((players, times))
            } else {
                None
            }
        })
    }

    /// How many times the permanent in `slot` was declared as an attacker this turn
    /// ([`Memo::Attacks`]), in a game with a card that asks.
    pub fn attacks_this_turn(&self, slot: L::Slot) -> L::Count {
        self.attacks(slot)
            .map_or(L::Count::ZERO, |(_, times)| times)
    }

    /// The players the permanent in `slot` attacked this turn ([`Memo::Attacks`]), in a game with a
    /// card that asks. The controller of an attacked planeswalker and the protector of an attacked
    /// battle are none of them.
    pub fn players_attacked(&self, slot: L::Slot) -> PlayerSet {
        self.attacks(slot)
            .map_or(PlayerSet::NOBODY, |(players, _)| players)
    }
}
