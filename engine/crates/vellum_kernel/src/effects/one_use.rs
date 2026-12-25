//! Rule changes read by their entry: a permission that one use ends, and the permanents an effect
//! changes a rule for.
//!
//! "You may cast a creature spell from your graveyard this turn." is a rule change on a player
//! ([`Continuous::Rule`](super::Continuous::Rule)) that allows one cast. Each time an ability says it, it starts an entry of
//! its own, so two activations allow two casts, and each cast ends one entry
//! ([`State::use_up_rule`]).
//!
//! Implements: none. Finds and ends entries for the rules that read them.

use crate::bitboard::Bitboard;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::rule_changes::{RuleId, Rules};
use crate::state::State;

use super::{Affects, ContinuousEffect, Kinds, Payload};

impl<L: Layout> State<L> {
    /// The first effect to have begun, of those that change the rule `rule` for `player`.
    fn first_rule_effect(&self, player: Seat, rule: RuleId) -> Option<&ContinuousEffect<L>> {
        (self.effects.of(Kinds::RULE).iter()).find(|e| e.player_rule() == Some((player, rule)))
    }

    /// The card whose spell or ability began the effect that [`State::use_up_rule`] would end.
    pub fn rule_effect_source(&self, player: Seat, rule: RuleId) -> Option<L::Card> {
        self.first_rule_effect(player, rule).map(|e| e.source)
    }

    /// Ends one effect that changes the rule `rule` for `player`, the first to have begun, as its
    /// one use is made. Another such effect stays in force. Says whether there was one.
    #[cold]
    #[inline(never)]
    pub fn use_up_rule(&mut self, player: Seat, rule: RuleId) -> bool {
        let Some(timestamp) = self.first_rule_effect(player, rule).map(|e| e.timestamp) else {
            return false;
        };
        let done = (self.effects)
            .end(|e| !(e.timestamp == timestamp && e.player_rule() == Some((player, rule))));
        self.settle_ended(done);
        done.any
    }

    /// The permanents that resolved effects change one of `rules` for. With no effect that
    /// changes a rule live, one AND.
    pub fn under_effect_rules(&self, rules: Rules) -> Bitboard<L::Slot> {
        (self.effects.of(Kinds::RULE).iter())
            .filter_map(|e| match (e.affected, e.payload) {
                (Affects::Object { slot, .. }, Payload::Rule(rule) | Payload::RuleBy(rule, _))
                    if rules.contains(rule) =>
                {
                    Some(slot)
                }
                _ => None,
            })
            .collect()
    }
}
