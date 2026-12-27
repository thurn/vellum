//! Which spells a rule change gives rebound.
//!
//! Implements: none. The rules crate's `casting::stack` holds what rebound does.

use vellum_card::{Governed, Words};

use super::Evaluate as _;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::rule_changes::RuleKind;
use crate::state::State;
use crate::table::GameTable;

impl<L: Layout> State<L> {
    /// Whether a rule change in force gives rebound to the spell in `slot`, which `controller`
    /// controls ([`Governed::GrantRebound`]). The derived state must be up to date. One test of the
    /// table in a game with no card that gives rebound.
    #[inline]
    pub fn is_given_rebound(&self, t: &GameTable, slot: L::Slot, controller: Seat) -> bool {
        !t.rules_of(RuleKind::GrantRebound).is_empty() && self.given_rebound(t, slot, controller)
    }

    /// [`State::is_given_rebound`] in a game with a card that gives rebound, out of line.
    #[cold]
    #[inline(never)]
    fn given_rebound(&self, t: &GameTable, slot: L::Slot, controller: Seat) -> bool {
        let in_force = self
            .rules_for(controller)
            .common(t.rules_of(RuleKind::GrantRebound));
        in_force.iter().any(|id| {
            matches!(t.rule(id).what, Governed::GrantRebound(spells)
                if spells.matches(self, t, slot, controller, &Words::NONE))
        })
    }
}
