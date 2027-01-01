//! An opponent picked at random ([`Recipients::RandomOpponent`]), whom only an instruction that deals
//! one amount of damage reads.

use super::Malformed;
use crate::effect::{Amount, Effect, Recipients};
use crate::{CounterEffect, DamageInstruction};

/// What the check says of an effect that [`unread`] refuses.
pub(super) const UNREAD: Malformed =
    Malformed::NotYet("Recipients::RandomOpponent outside Effect::DealDamage");

/// Whether `effect` names a [`Recipients::RandomOpponent`] and is no [`Effect::DealDamage`], the
/// one instruction that reads it.
pub(super) const fn unread(effect: &Effect) -> bool {
    if let Effect::Damage(DamageInstruction::DealDamageSplit { parts, .. }) = effect {
        return in_parts(parts);
    }
    if let Effect::Damage(
        DamageInstruction::DealDamageFrom { to, .. }
        | DamageInstruction::DealDamageFromExcess { to, .. },
    ) = effect
    {
        return matches!(to, Recipients::RandomOpponent);
    }
    matches!(
        effect,
        Effect::Damage(
            DamageInstruction::DealDamageUnpreventable {
                to: Recipients::RandomOpponent,
                ..
            } | DamageInstruction::DealDamageUnstoppable {
                to: Recipients::RandomOpponent,
                ..
            } | DamageInstruction::DealDamageExcess {
                to: Recipients::RandomOpponent,
                ..
            } | DamageInstruction::PreventDamage {
                to: Recipients::RandomOpponent,
                ..
            }
        ) | Effect::Counters(CounterEffect::RemoveAllCountersFrom(
            Recipients::RandomOpponent
        ))
    )
}

const fn in_parts(parts: &[(Recipients, Amount)]) -> bool {
    let mut i = 0;
    while i < parts.len() {
        if matches!(parts[i].0, Recipients::RandomOpponent) {
            return true;
        }
        i += 1;
    }
    false
}
