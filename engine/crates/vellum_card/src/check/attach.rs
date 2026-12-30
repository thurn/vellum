//! What a permanent put onto the battlefield attached to something can be.

use crate::PutOnto;
use crate::effect::Objects;

/// Whether [`crate::Effect::PutOntoAttached`] can attach `put` (never attacking).
pub(super) const fn attaches_each(put: &PutOnto, _ability: &crate::Ability) -> bool {
    let ok = matches!(
        put.objects,
        Objects::Target(_)
            | Objects::This
            | Objects::ThisIn(_)
            | Objects::TriggeredOn
            | Objects::TriggeredOnIn(_)
            | Objects::TriggeringSpellTarget
            | Objects::Each
            | Objects::Those
            | Objects::VoteLeaders
            | Objects::LastOfThose
            | Objects::GotCounters
            | Objects::LookedAt
            | Objects::CarriedPart(_)
            | Objects::InZoneOf { .. }
            | Objects::CardsIn { .. }
    );
    ok && put.attacking.is_none() && put.attacking_if.is_none()
}
