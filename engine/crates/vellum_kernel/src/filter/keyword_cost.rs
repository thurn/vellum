//! Whether an object has a keyword that names another cost to cast it for.
//!
//! Implements: none. The rules of each such keyword are with the casts it offers.

use vellum_card::{CostKeyword, Governed, Words, Zone};

use super::Evaluate as _;
use crate::layout::Layout;
use crate::rule_changes::RuleKind;
use crate::state::State;
use crate::table::GameTable;

impl<L: Layout> State<L> {
    /// Whether the object in `slot` has `keyword`: the face that is up prints it (a face-down
    /// object has no text), or it is a spell to which a rule change in force gives it, as "Each
    /// Assassin spell you cast has freerunning {B}{B}." does. A card in another zone is no spell,
    /// so only what it prints counts. Out of line: only a game with a card that asks comes here.
    #[cold]
    #[inline(never)]
    pub fn has_keyword_cost(&self, t: &GameTable, slot: L::Slot, keyword: CostKeyword) -> bool {
        if self.object(slot).face().is_face_down() {
            return false;
        }
        (self.copiable(slot).face(t)).prints_keyword(keyword)
            || self.is_given_keyword_cost(t, slot, keyword)
    }

    /// Whether a rule change in force gives `keyword` to the spell in `slot`.
    fn is_given_keyword_cost(&self, t: &GameTable, slot: L::Slot, keyword: CostKeyword) -> bool {
        if self.object(slot).zone() != Zone::Stack {
            return false;
        }
        let caster = self.controller(slot);
        let in_force = (self.rules_for(caster)).common(t.rules_of(RuleKind::KeyedCost));
        in_force.iter().any(|id| {
            matches!(t.rule(id).what, Governed::KeyedCost { spells, keyword: given, .. }
                if given == keyword && spells.matches(self, t, slot, caster, &Words::NONE))
        })
    }
}
