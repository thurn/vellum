//! What an effect may ask about the permanent that its ability triggered on after an earlier
//! instruction has moved that permanent.
//!
//! Implements: none. `vellum_rules`' `Scene` reads the last known information.

use super::movement::moved_by;
use super::{Checked, Malformed, Scope};
use crate::ability::{Ability, Behavior};
use crate::effect::{Branches, Effect, Objects};
use crate::trigger::{Subject, Trigger, TriggerEvent};

/// Whether the power and toughness of what `trigger` is about are read as it last existed on the
/// battlefield, once it has left ([CR 608.2h]): "if it's no longer in that zone ... the effect uses
/// the object's last known information." Only a permanent keeps them so, and these events are about one permanent.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
pub(super) const fn keeps_stats(trigger: Option<&Trigger>) -> bool {
    matches!(
        trigger,
        Some(Trigger {
            event: TriggerEvent::Enters
                | TriggerEvent::Attacks
                | TriggerEvent::Blocks { .. }
                | TriggerEvent::BecomesBlocked { .. }
                | TriggerEvent::BecomesBlockedByAtLeast(_)
                | TriggerEvent::BlocksOrBecomesBlocked { .. },
            batched: false,
            ..
        })
    )
}

/// Whether what `trigger` is about is a spell, whose mana value is read as it last existed on the
/// stack once an instruction has countered or moved it, with the X it was cast for ([CR 608.2h]):
/// "if it's no longer in that zone ... the effect uses the object's last known information."
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
pub(super) const fn keeps_spell(trigger: Option<&Trigger>) -> bool {
    matches!(
        trigger,
        Some(Trigger {
            event: TriggerEvent::Casts,
            batched: false,
            ..
        })
    )
}

/// Whether `objects` is or includes the object the ability triggered on, wherever that is.
const fn names_triggered_on(objects: &Objects) -> bool {
    if let Objects::And(one, other) = objects {
        names_triggered_on(one) || names_triggered_on(other)
    } else {
        matches!(objects, Objects::TriggeredOn)
    }
}

/// Whether an instruction of `effect`, or one it holds, moves what its delayed ability carries
/// ([`Objects::Carried`]).
const fn moves_carried(effect: &Effect) -> bool {
    if let Some(objects) = moved_by(effect)
        && names_carried(objects)
    {
        return true;
    }
    match effect.branches() {
        Branches::Sequence(effects) | Branches::OneOf(effects) => any_moves_carried(effects),
        Branches::If {
            then, otherwise, ..
        } => moves_carried(then) || matches!(otherwise, Some(other) if moves_carried(other)),
        Branches::FirstWilling(first, other) => moves_carried(first) || moves_carried(other),
        Branches::May(body)
        | Branches::Unless(body, _)
        | Branches::ForEachPlayer(body)
        | Branches::ForEachObject(body)
        | Branches::Within(body) => moves_carried(body),
        Branches::Repeat { body, action, .. } => {
            moves_carried(body) || matches!(action, Some(action) if moves_carried(action))
        }
        Branches::Table(zero_or_less, rows) => {
            let mut row = 0;
            while row < rows.len() {
                if any_moves_carried(rows[row].effect) {
                    return true;
                }
                row += 1;
            }
            any_moves_carried(zero_or_less)
        }
        Branches::Flips([won, lost, all]) => {
            moves_carried(won) || moves_carried(lost) || moves_carried(all)
        }
        Branches::Single => false,
    }
}

const fn any_moves_carried(effects: &[Effect]) -> bool {
    let mut i = 0;
    while i < effects.len() {
        if moves_carried(&effects[i]) {
            return true;
        }
        i += 1;
    }
    false
}

const fn names_carried(objects: &Objects) -> bool {
    if let Objects::And(one, other) = objects {
        names_carried(one) || names_carried(other)
    } else {
        matches!(objects, Objects::Carried)
    }
}

/// Whether `effect` delays one of `abilities` to move what it carries, and carries the permanent
/// that the trigger saw leave. A delayed ability that only reads it, as a copy of it does, sees
/// its last known information ([CR 608.2h]).
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
const fn delays_a_move_of_triggered_on(effect: &Effect, abilities: &[Ability]) -> bool {
    let Effect::Delay {
        ability,
        object: Some(object),
        ..
    } = effect
    else {
        return false;
    };
    names_triggered_on(object)
        && ability.index() < abilities.len()
        && matches!(abilities[ability.index()].body(), Behavior::Data(later) if moves_carried(later))
}

/// Whether [`Objects::TriggeredOn`] finds nothing for `trigger`, because it names the permanent as
/// it was on the battlefield and that permanent has left (see [CR 400.7]): "An object that moves
/// from one zone to another becomes a new object". For "when enchanted creature dies" and a carried
/// creature's death, the reference finds the card in the graveyard too.
///
/// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
const fn has_departed(trigger: &Trigger) -> bool {
    let found = matches!(trigger.event, TriggerEvent::Dies)
        && matches!(trigger.subject, Subject::AttachedTo | Subject::Carried(_));
    !found
        && !trigger.batched
        && matches!(
            trigger.event,
            TriggerEvent::Dies
                | TriggerEvent::DiesOrExiled
                | TriggerEvent::DiesOrPutIntoCommandZone
                | TriggerEvent::Leaves
        )
}

impl Scope<'_> {
    /// "Whenever a creature dies, return that card to its owner's hand" moves the card that the
    /// creature became ([`Objects::TriggeredOnIn`]). An instruction that moves
    /// [`Objects::TriggeredOn`] there, now or from a delayed ability, would do nothing.
    pub(super) const fn moves_what_is_there(self, effect: &Effect) -> Checked {
        let Some(trigger) = self.ability.trigger() else {
            return Ok(());
        };
        if !has_departed(trigger) {
            return Ok(());
        }
        if matches!(moved_by(effect), Some(objects) if names_triggered_on(objects))
            || delays_a_move_of_triggered_on(effect, self.face.abilities)
        {
            Err(Malformed::Departed)
        } else {
            Ok(())
        }
    }
}
