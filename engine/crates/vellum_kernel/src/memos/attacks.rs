//! How many times a permanent attacked this turn, and which players it attacked: "for each time it
//! has attacked this turn", "each player this creature attacked this turn".
//!
//! Implements: none. Stores what the combat rules of `vellum_rules` note of each declared attacker.

use super::{Kinds, Memo};
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::last_known::LastKnown;
use crate::layout::{Layout, Number as _, Queue as _};
use crate::object::ObjectRef;
use crate::player_set::CombatHistory;
use crate::state::State;
use crate::trackers::Tracker;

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

    /// Has each card in exile exiled with the permanent in `slot` count the attack that
    /// [`State::count_attack`] just counted: the card may be played because of it after the
    /// permanent has left ([`vellum_card::Condition::AttackedWithThis`]).
    ///
    /// # Errors
    ///
    /// The number or the memo store is full.
    #[cold]
    #[inline(never)]
    pub fn count_attack_for_exiled(&mut self, slot: L::Slot) -> Result<(), Full> {
        for card in self.exiled_by_abilities_of(self.object_ref(slot)).iter() {
            self.count_attack(card)?;
        }
        Ok(())
    }

    /// Has each card in exile of `cards`, just exiled with `source`, remember that `source` has
    /// attacked this turn, if it has: as `source` remembers it, or as it did when it left
    /// ([`crate::last_known::LastKnown`]).
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn learn_attacks(
        &mut self,
        cards: Bitboard<L::Slot>,
        source: ObjectRef<L>,
    ) -> Result<(), Full> {
        let attacked = if self.is_current(source) {
            self.attacked_this_turn(source.slot)
        } else {
            (self.last_known(source)).is_some_and(LastKnown::attacked_this_turn)
        };
        if attacked {
            for card in cards.iter() {
                if !self.attacked_this_turn(card) {
                    self.count_attack(card)?;
                }
            }
        }
        Ok(())
    }

    /// Whether the permanent in `slot`, or the permanent that the card in `slot` was exiled with, was
    /// declared as an attacker this turn, in a game with a card that asks. The active player
    /// declared it: no other player attacks (see CR 508.1).
    #[inline]
    pub fn attacked_this_turn(&self, slot: L::Slot) -> bool {
        self.attacks(slot).is_some()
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

    /// What a last-known row keeps of the attacks of the permanent in `slot` this turn. A game
    /// whose cards ask only whether a permanent attacked ([`vellum_card::Filter::AttackedThisTurn`])
    /// tracks that and has no memo of whom it attacked, so the row then names no player.
    #[inline]
    pub(crate) fn combat_history(&self, slot: L::Slot) -> CombatHistory {
        if let Some((players, _)) = self.attacks(slot) {
            CombatHistory::attacking(players)
        } else if self.tracked(Tracker::AttackedThisTurn, slot) {
            CombatHistory::attacking(PlayerSet::NOBODY)
        } else {
            CombatHistory::default()
        }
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
