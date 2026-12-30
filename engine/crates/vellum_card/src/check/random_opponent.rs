//! An opponent picked at random ([`Recipients::RandomOpponent`]), whom only an instruction that deals
//! one amount of damage reads.

use super::Malformed;
use crate::effect::{Amount, Effect, Recipients};

/// What the check says of an effect that [`unread`] refuses.
pub(super) const UNREAD: Malformed =
    Malformed::NotYet("Recipients::RandomOpponent outside Effect::DealDamage");

/// Whether `effect` names a [`Recipients::RandomOpponent`] and is no [`Effect::DealDamage`], the
/// one instruction that reads it.
pub(super) const fn unread(effect: &Effect) -> bool {
    if let Effect::DealDamageSplit { parts, .. } = effect {
        return in_parts(parts);
    }
    if let Effect::DealDamageFrom { to, .. } | Effect::DealDamageFromExcess { to, .. } = effect {
        return matches!(to, Recipients::RandomOpponent);
    }
    matches!(
        effect,
        Effect::DealDamageUnpreventable {
            to: Recipients::RandomOpponent,
            ..
        } | Effect::DealDamageUnstoppable {
            to: Recipients::RandomOpponent,
            ..
        } | Effect::DealDamageExcess {
            to: Recipients::RandomOpponent,
            ..
        } | Effect::PreventDamage {
            to: Recipients::RandomOpponent,
            ..
        } | Effect::RemoveAllCountersFrom(Recipients::RandomOpponent)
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
