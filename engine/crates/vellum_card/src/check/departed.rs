//! What an effect may ask about the permanent that its ability triggered on after an earlier
//! instruction has moved that permanent.
//!
//! Implements: none. `vellum_rules`' `Scene` reads the last known information.

use super::movement::moved_by;
use super::{Checked, Malformed, Scope};
use crate::effect::{Effect, Objects};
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
    /// [`Objects::TriggeredOn`] there would do nothing.
    pub(super) const fn moves_what_is_there(self, effect: &Effect) -> Checked {
        match (self.ability.trigger(), moved_by(effect)) {
            (Some(trigger), Some(objects))
                if has_departed(trigger) && names_triggered_on(objects) =>
            {
                Err(Malformed::Departed)
            }
            _ => Ok(()),
        }
    }
}
