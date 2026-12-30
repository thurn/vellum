//! A target and the creatures its player controls ([`Recipients::TargetAndCreatures`]), whom only an
//! instruction that deals one amount of damage to all of them reads.

use super::Malformed;
use crate::effect::{Amount, Effect, Recipients};

/// What the check says of an effect that [`unread`] refuses.
pub(super) const UNREAD: Malformed =
    Malformed::NotYet("Recipients::TargetAndCreatures outside Effect::DealDamage");

/// Whether `effect` names a [`Recipients::TargetAndCreatures`] and is no
/// [`Effect::DealDamage`], the one instruction that reads it.
pub(super) const fn unread(effect: &Effect) -> bool {
    if let Effect::DealDamageSplit { parts, .. } = effect {
        return in_parts(parts);
    }
    matches!(
        effect,
        Effect::DealDamageFrom {
            to: Recipients::TargetAndCreatures(_),
            ..
        } | Effect::DealDamageUnpreventable {
            to: Recipients::TargetAndCreatures(_),
            ..
        } | Effect::DealDamageUnstoppable {
            to: Recipients::TargetAndCreatures(_),
            ..
        } | Effect::PreventDamage {
            to: Recipients::TargetAndCreatures(_),
            ..
        } | Effect::RemoveAllCountersFrom(Recipients::TargetAndCreatures(_))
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
