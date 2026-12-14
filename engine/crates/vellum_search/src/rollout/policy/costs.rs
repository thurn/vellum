//! The rollout policy for activated abilities whose cost mills and whose only effect adds mana:
//! Millikin's and Deranged Assistant's "{T}, Mill a card: Add {C}." Such an ability is no mana
//! ability (see CR 605.1a), so it is offered at priority, and scored as any other activation it
//! would let a rollout mill its own library away for mana it never spends.

use vellum_engine::Layout;
use vellum_engine::card::{Ability, Behavior, Effect};

use super::Policy;

impl<L: Layout> Policy<'_, L> {
    /// The score of activating `a` when its cost mills and its only effect adds mana: 0, so a
    /// rollout never chooses it, or `None` for any other ability, which is scored as usual. It
    /// reads only the ability, which the activating player sees.
    #[inline]
    pub(super) fn milling_cost_worth(a: &Ability) -> Option<i32> {
        a.cost().mills()?;
        only_adds_mana(a).then_some(0)
    }
}

/// Whether the only effect of `a` adds mana.
#[cold]
#[inline(never)]
fn only_adds_mana(a: &Ability) -> bool {
    matches!(
        a.body(),
        Behavior::Data(
            Effect::AddMana { .. }
                | Effect::AddManaOfKind { .. }
                | Effect::AddManaInAnyCombination { .. }
                | Effect::AddManaOfOneColor { .. }
        )
    )
}
