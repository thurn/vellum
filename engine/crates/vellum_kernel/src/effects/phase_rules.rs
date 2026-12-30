//! The rule changes that last for one phase an effect added to the turn, as "Only land creatures
//! can attack during that combat phase." does.
//!
//! An added phase is known by the number of its first step in the turn's plan, which no other
//! edit of the plan changes. While that step still lies ahead, the phase has not begun and its
//! rules wait; once the step has been taken they are in force, until the phase ends and the
//! rules engine ends them ([`State::end_phase_rules`]).
//!
//! Implements: none. Reads the Effects store's rule changes, cited where the rules read them.

use super::{Affects, Kinds, Payload};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::rule_changes::RuleId;
use crate::state::State;

impl<L: Layout> State<L> {
    /// The rule changes in force for the phase being played alone, each with the player whose
    /// spell or ability added the phase and the number of the phase's first step.
    #[inline]
    pub fn phase_rules(&self) -> impl Iterator<Item = (Seat, RuleId, u32)> + '_ {
        self.effects
            .of(Kinds::IN_PHASE)
            .iter()
            .filter_map(|e| match (e.affected, e.payload) {
                (Affects::Player(player), Payload::InPhase(rule, step))
                    if !self.turn_plan.schedules(step) =>
                {
                    Some((player, rule, step))
                }
                _ => None,
            })
    }

    /// Ends the rule changes of the phase being played, as it ends. Those of a phase still to
    /// come stay.
    pub fn end_phase_rules(&mut self) {
        if self.effects.kinds.0 & Kinds::IN_PHASE == 0 {
            return;
        }
        let plan = &self.turn_plan;
        // No layer reads a phase's rule, so nothing settles but the store itself.
        let _ended = self
            .effects
            .end(|e| !matches!(e.payload, Payload::InPhase(_, step) if !plan.schedules(step)));
    }
}
