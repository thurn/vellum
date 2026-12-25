//! "When damage is prevented this way" ([`Effect::PreventDamage`]'s `then`) and "for each color"
//! ([`Effect::ForEachColor`]): the shape each instruction needs.

use super::{Checked, Malformed};
use crate::definition::Face;
use crate::effect::{Amount, Effect, Objects, Players, PreventSide, Prevention, Recipients};
use crate::ids::Zone;
use crate::index::AbilityIx;
use crate::prompt::Purpose;
use crate::trigger::TriggerEvent;

/// A `then` names a reflexive ability of `face` and belongs to a shield on you that the next
/// damage uses up ([`Malformed::PreventionRider`]): the waiting ability is found by its card
/// and its controller, the player with the shield. A [`Prevention::AllFromSources`] is about
/// damage to you and the permanents of a filter. The body of an [`Effect::ForEachColor`] is
/// a choice and the counters put on what was chosen ([`Malformed::ForEachColor`]).
#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "only these two instructions have a shape to check"
)]
pub(super) const fn rider(face: &Face, effect: &Effect) -> Checked {
    match effect {
        // Each shield is on you, whom its filters read as "you", and outlasts the resolution.
        Effect::PreventDamage {
            to,
            prevention: Prevention::AllFromSources,
            from,
            side,
            then,
            ..
        } => {
            let yours = matches!(
                to,
                Recipients::Players(Players::You)
                    | Recipients::Permanents(Objects::All {
                        zone: Zone::Battlefield,
                        ..
                    })
                    | Recipients::Both(
                        Players::You,
                        Objects::All {
                            zone: Zone::Battlefield,
                            ..
                        }
                    )
            );
            match from {
                Some(from) if yours && matches!(side, PreventSide::To) && then.is_none() => {
                    if from.needs_a_resolution() {
                        Err(Malformed::ShieldFilter)
                    } else {
                        Ok(())
                    }
                }
                _ => Err(Malformed::NotYet(
                    "`Prevention::AllFromSources` without a `from`, or for anything but damage to you and the permanents of a filter",
                )),
            }
        }
        Effect::PreventDamage {
            to,
            prevention,
            side,
            then: Some(then),
            ..
        } => {
            let yours = matches!(to, Recipients::Players(Players::You))
                && matches!(prevention, Prevention::NextTime)
                && matches!(side, PreventSide::To);
            if yours && reflexive(face, *then) {
                Ok(())
            } else {
                Err(Malformed::PreventionRider)
            }
        }
        Effect::ForEachColor(Effect::Sequence(
            [
                Effect::Choose {
                    among: Objects::All { .. },
                    prompt,
                    optional: false,
                    hidden: false,
                    ..
                },
                Effect::AddCounters {
                    objects: Objects::Those,
                    count: Amount::Fixed(_),
                    ..
                },
            ],
        )) if matches!(prompt.purpose, Purpose::ChooseOfColor) => Ok(()),
        Effect::ForEachColor(_) => Err(Malformed::ForEachColor),
        _ => Ok(()),
    }
}

/// Whether `ability` of `face` is written with [`crate::Trigger::REFLEXIVE`].
const fn reflexive(face: &Face, ability: AbilityIx) -> bool {
    ability.index() < face.abilities.len()
        && matches!(
            face.abilities[ability.index()].trigger(),
            Some(t) if t.delayed && matches!(t.event, TriggerEvent::Reflexive)
        )
}
