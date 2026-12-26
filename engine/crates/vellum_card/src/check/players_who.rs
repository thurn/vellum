//! Players named by a condition ([`Recipients::PlayersWho`]), whom only an instruction that deals
//! one amount of damage to all of them reads.

use crate::effect::{Amount, Effect, Recipients};

/// Whether `effect` deals or prevents damage, or removes counters, in a way that does not read the condition of a
/// [`Recipients::PlayersWho`] it names ([`super::Malformed::PlayersWho`]).
pub(super) const fn unread(effect: &Effect) -> bool {
    if let Effect::DealDamageFrom {
        to: Recipients::PlayersWho(..),
        ..
    }
    | Effect::PreventDamage {
        to: Recipients::PlayersWho(..),
        ..
    }
    | Effect::RemoveAllCountersFrom(Recipients::PlayersWho(..)) = effect
    {
        return true;
    }
    if let Effect::DealDamageSplit { parts, .. } = effect {
        return in_parts(parts);
    }
    false
}

const fn in_parts(parts: &[(Recipients, Amount)]) -> bool {
    let mut i = 0;
    while i < parts.len() {
        if matches!(parts[i].0, Recipients::PlayersWho(..)) {
            return true;
        }
        i += 1;
    }
    false
}
