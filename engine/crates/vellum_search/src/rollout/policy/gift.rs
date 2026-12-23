//! The rollout policy for promising a gift as a spell is cast (see CR 702.174a).

use vellum_engine::Layout;
use vellum_engine::card::{CastingKind, Condition, Face, Players, TargetSpec};

use super::{Policy, whose};

impl<L: Layout> Policy<'_, L> {
    /// What promising `f`'s gift is worth. Gift gives an opponent something (CR 702.174d-i),
    /// so it is promised only for what the promise unlocks: an ability other than the gift
    /// that has an effect only if the gift was promised and whose first target would hit
    /// something worth hitting among the permanents in sight, as Scrapshooter's "destroy
    /// target artifact or enchantment an opponent controls". A spell whose promise changes what
    /// it may target ("instead counter target spell") is also promised when only the promised
    /// target has anything to choose.
    pub(super) fn gift_worth(&self, f: &Face) -> i32 {
        let unlocks = f.abilities.iter().any(|a| {
            a.gift().is_none()
                && a.condition()
                    .is_some_and(|c| *c == Condition::Paid(CastingKind::Gift))
                && a.targets().first().is_some_and(|spec| self.sweep(spec) > 0)
        });
        let widens = f.spell_ability().is_some_and(|a| {
            let specs = a.targets();
            let promised = specs.iter().find(|s| s.if_paid == Some(CastingKind::Gift));
            let unpromised = (specs.iter()).find(|s| s.unless_paid == Some(CastingKind::Gift));
            let hits = |spec: &TargetSpec| {
                let friendly = matches!(whose(&spec.filter), Some(Players::You));
                self.best_target(spec, friendly).is_some()
            };
            (promised.zip(unpromised)).is_some_and(|(with, without)| !hits(without) && hits(with))
        });
        if unlocks || widens { 5 } else { -10 }
    }
}
