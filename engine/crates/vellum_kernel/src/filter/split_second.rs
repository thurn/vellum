//! Which spells a rule change gives split second.
//!
//! Implements: none. The rules crate's `casting::legal::split_second` holds what split second does.

use vellum_card::{Governed, Words};

use super::Evaluate as _;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::rule_changes::RuleKind;
use crate::state::State;
use crate::table::GameTable;

impl<L: Layout> State<L> {
    /// Whether a rule change in force gives split second to the spell in `slot`, which `controller`
    /// controls ([`Governed::GrantSplitSecond`]). The derived state must be up to date. One test of
    /// the table in a game with no card that gives split second.
    #[inline]
    pub fn is_given_split_second(&self, t: &GameTable, slot: L::Slot, controller: Seat) -> bool {
        !t.rules_of(RuleKind::GrantSplitSecond).is_empty()
            && self.given_split_second(t, slot, controller)
    }

    /// [`State::is_given_split_second`] in a game with a card that gives it, out of line.
    #[cold]
    #[inline(never)]
    fn given_split_second(&self, t: &GameTable, slot: L::Slot, controller: Seat) -> bool {
        let in_force = self
            .rules_for(controller)
            .common(t.rules_of(RuleKind::GrantSplitSecond));
        in_force.iter().any(|id| {
            matches!(t.rule(id).what, Governed::GrantSplitSecond(spells)
                if spells.matches(self, t, slot, controller, &Words::NONE))
        })
    }
}
