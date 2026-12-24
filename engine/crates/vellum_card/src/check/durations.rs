//! Durations that follow a permanent other than the source of the ability: the counters on what
//! an effect is on ([`Duration::WhileAffectedHas`]) and the Aura or Equipment attached to it
//! ([`Duration::WhileAttachedToIt`]).

use crate::continuous::{Duration, Modification};
use crate::effect::{Effect, Objects, Players};

use super::{Checked, Malformed, Scope};

/// How long the effect `effect` starts lasts, if it says so and one of these durations could be
/// asked of it.
#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "no other instruction starts an effect that one of these durations could be on"
)]
const fn lasting(effect: &Effect) -> Option<Duration> {
    match effect {
        Effect::Modify { duration, .. }
        | Effect::ModifyByChoice(crate::effect::ByChoice { duration, .. })
        | Effect::ChangeText { duration, .. }
        | Effect::ChangeRule { duration, .. }
        | Effect::ChangeMana { duration, .. }
        | Effect::BecomeCopy { duration, .. }
        | Effect::PermitCast { duration, .. }
        | Effect::ReplaceDamage { duration, .. }
        | Effect::ReplaceUntil { duration, .. } => Some(*duration),
        _ => None,
    }
}

impl Scope<'_> {
    /// Whether the duration of `effect` follows something its instruction can follow.
    /// [`Duration::WhileAffectedHas`] is only for [`Effect::Modify`], whose permanent has the
    /// counters. [`Duration::WhileAttachedToIt`] is only for a change of control and a copy
    /// effect, each kept by one attachment: the source, or what became attached.
    /// [`Duration::EndOfTheirNextTurn`] is only for a permission to one player.
    #[allow(
        clippy::wildcard_enum_match_arm,
        reason = "no other instruction permits a player to cast"
    )]
    pub(super) const fn followed(self, effect: &Effect) -> Checked {
        match lasting(effect) {
            Some(Duration::WhileAffectedHas(_)) if !matches!(effect, Effect::Modify { .. }) => {
                Err(Malformed::WhileAffectedHas)
            }
            Some(Duration::EndOfTheirNextTurn) => match effect {
                Effect::PermitCast {
                    player:
                        Players::OwnerOf(_)
                        | Players::EachPlayer
                        | Players::EachOpponent
                        | Players::EachOther(_),
                    ..
                } => Err(Malformed::TheirNextTurn),
                Effect::PermitCast { .. } => Ok(()),
                _ => Err(Malformed::TheirNextTurn),
            },
            Some(Duration::WhileAttachedToIt(objects)) => {
                let kept = if let Effect::Modify { modifications, .. } = effect {
                    only_control(modifications)
                } else {
                    matches!(effect, Effect::BecomeCopy { .. })
                };
                if kept && matches!(objects, Objects::This | Objects::Carried) {
                    self.objects(objects)
                } else {
                    Err(Malformed::WhileAttachedToIt)
                }
            }
            _ => Ok(()),
        }
    }
}

/// Whether each of `modifications` gives a player control.
const fn only_control(modifications: &[Modification]) -> bool {
    let mut i = 0;
    while i < modifications.len() {
        if !matches!(
            modifications[i],
            Modification::Control | Modification::ControlBy(_)
        ) {
            return false;
        }
        i += 1;
    }
    true
}
