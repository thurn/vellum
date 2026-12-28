//! What a permanent put onto the battlefield attached to something can be.

use crate::PutOnto;
use crate::effect::Objects;

/// Whether [`crate::Effect::PutOntoAttached`] can attach `put` (never attacking).
pub(super) const fn attaches_each(put: &PutOnto, ability: &crate::Ability) -> bool {
    let t = ability.targets();
    let ok = if let Objects::Target(s) = put.objects {
        s.index() >= t.len() || !t[s.index()].several()
    } else {
        matches!(
            put.objects,
            Objects::This
                | Objects::ThisIn(_)
                | Objects::TriggeredOn
                | Objects::TriggeredOnIn(_)
                | Objects::TriggeringSpellTarget
                | Objects::Each
                | Objects::Those
                | Objects::LastOfThose
                | Objects::LookedAt
                | Objects::CarriedPart(_)
                | Objects::InZoneOf { .. }
                | Objects::CardsIn { .. }
        )
    };
    ok && put.attacking.is_none() && put.attacking_if.is_none()
}
