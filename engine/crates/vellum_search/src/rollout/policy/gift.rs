//! The rollout policy for promising a gift as a spell is cast (see CR 702.174a).

use vellum_engine::Layout;
use vellum_engine::card::{CastingKind, Condition, Face};

use super::Policy;

impl<L: Layout> Policy<'_, L> {
    /// What promising `f`'s gift is worth. Gift gives an opponent something (CR 702.174d-i),
    /// so it is promised only for what the promise unlocks: an ability other than the gift
    /// that has an effect only if the gift was promised and whose first target would hit
    /// something worth hitting among the permanents in sight, as Scrapshooter's "destroy
    /// target artifact or enchantment an opponent controls".
    pub(super) fn gift_worth(&self, f: &Face) -> i32 {
        let unlocks = f.abilities.iter().any(|a| {
            a.gift().is_none()
                && a.condition()
                    .is_some_and(|c| *c == Condition::Paid(CastingKind::Gift))
                && a.targets().first().is_some_and(|spec| self.sweep(spec) > 0)
        });
        if unlocks { 5 } else { -10 }
    }
}
