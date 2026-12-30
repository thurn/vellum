//! Which spells a rule change gives split second.
//!
//! Implements: none. The rules crate's `casting::legal::split_second` holds what split second does.

use vellum_card::{Filter, Governed, Words};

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
        // "Each spell you cast" is about the player who cast it, whoever controls it now, and
        // "spells you control" about its controller.
        let is_given_to = |player: Seat, by_casting: bool| {
            let in_force = (self.rules_for(player)).common(t.rules_of(RuleKind::GrantSplitSecond));
            in_force.iter().any(|id| {
                matches!(t.rule(id).what, Governed::GrantSplitSecond(spells)
                    if matches!(spells, Filter::PaidWithManaFrom(_)) == by_casting
                        && spells.matches(self, t, slot, player, &Words::NONE))
            })
        };
        is_given_to(controller, false)
            || is_given_to(self.spell_taken_from(slot).unwrap_or(controller), true)
    }
}
