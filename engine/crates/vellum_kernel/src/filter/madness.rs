//! Which cards a rule change gives madness.
//!
//! Implements: none. The rules crate's `keywords::madness` holds what madness does.

use vellum_card::{Governed, Words, Zone};

use super::Evaluate as _;
use crate::layout::Layout;
use crate::rule_changes::RuleKind;
use crate::state::State;
use crate::table::GameTable;

impl<L: Layout> State<L> {
    /// Whether a rule change in force gives madness to the card in `slot`, which isn't on the
    /// battlefield ([`Governed::GrantMadness`]). The player it is for is the card's owner, whoever
    /// controls the card. The filter reads the card as it is where it is. One test of the table in
    /// a game with no card that gives madness.
    #[inline]
    pub fn is_given_madness(&self, t: &GameTable, slot: L::Slot) -> bool {
        !t.rules_of(RuleKind::GrantMadness).is_empty() && self.given_madness(t, slot)
    }

    /// [`State::is_given_madness`] in a game with a card that gives madness, out of line.
    #[cold]
    #[inline(never)]
    fn given_madness(&self, t: &GameTable, slot: L::Slot) -> bool {
        if self.object(slot).zone() == Zone::Battlefield || self.object(slot).is_token() {
            return false;
        }
        let Some(owner) = self.object(slot).owner() else {
            return false;
        };
        let in_force = self
            .rules_for(owner)
            .common(t.rules_of(RuleKind::GrantMadness));
        in_force.iter().any(|id| {
            matches!(t.rule(id).what, Governed::GrantMadness(cards)
                if cards.matches(self, t, slot, owner, &Words::NONE))
        })
    }
}
