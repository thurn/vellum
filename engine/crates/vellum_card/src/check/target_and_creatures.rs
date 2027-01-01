//! A target and the creatures its player controls ([`Recipients::TargetAndCreatures`]), whom only an
//! instruction that deals one amount of damage to all of them reads.

use super::Malformed;
use crate::effect::{Amount, Effect, Recipients};
use crate::{CounterEffect, DamageInstruction};

/// What the check says of an effect that [`unread`] refuses.
pub(super) const UNREAD: Malformed =
    Malformed::NotYet("Recipients::TargetAndCreatures outside Effect::DealDamage");

/// Whether `effect` names a [`Recipients::TargetAndCreatures`] and is no
/// [`Effect::DealDamage`], the one instruction that reads it.
pub(super) const fn unread(effect: &Effect) -> bool {
    if let Effect::Damage(DamageInstruction::DealDamageSplit { parts, .. }) = effect {
        return in_parts(parts);
    }
    matches!(
        effect,
        Effect::Damage(
            DamageInstruction::DealDamageFrom {
                to: Recipients::TargetAndCreatures(_),
                ..
            } | DamageInstruction::DealDamageUnpreventable {
                to: Recipients::TargetAndCreatures(_),
                ..
            } | DamageInstruction::DealDamageUnstoppable {
                to: Recipients::TargetAndCreatures(_),
                ..
            } | DamageInstruction::PreventDamage {
                to: Recipients::TargetAndCreatures(_),
                ..
            }
        ) | Effect::Counters(CounterEffect::RemoveAllCountersFrom(
            Recipients::TargetAndCreatures(_)
        ))
    )
}

const fn in_parts(parts: &[(Recipients, Amount)]) -> bool {
    let mut i = 0;
    while i < parts.len() {
        if matches!(parts[i].0, Recipients::TargetAndCreatures(_)) {
            return true;
        }
        i += 1;
    }
    false
}
