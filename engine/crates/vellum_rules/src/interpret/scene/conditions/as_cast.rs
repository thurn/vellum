//! Whether a condition held as a spell became cast (`Condition::AsCast`).
//!
//! Implements: none. Reads what the spell remembers of its casting.

use vellum_card::Condition;

use crate::layout::Layout;

use super::Scene;

impl<L: Layout> Scene<'_, L> {
    /// Whether `condition` held as the resolving spell became cast, or the spell that became the
    /// permanent whose enters ability this is. A copy of a spell remembers nothing, since it was
    /// not cast (see CR 707.10). The answer never changes, and an ability with it as its
    /// intervening "if" triggered only because it held, so it still does once the permanent has
    /// left (see CR 603.4).
    #[cold]
    #[inline(never)]
    pub(super) fn held_as_cast(&self, condition: &Condition) -> bool {
        let of = &self.subject.of;
        let Some(source) = self.source() else {
            let ability = crate::stack::trigger::ability(self.t, of);
            return ability.kind() == crate::card::AbilityKind::Triggered
                && match ability.condition() {
                    Some(Condition::AsCast(asked)) => *asked == condition,
                    Some(Condition::Any(parts)) => parts.iter().any(
                        |part| matches!(part, Condition::AsCast(asked) if *asked == condition),
                    ),
                    _ => false,
                };
        };
        (self.s).held_as_cast(self.t, source.slot, of.card, of.face, condition)
    }
}
