//! What only a triggered ability keeps to note: types, and the kinds of counters put.

use crate::ability::Ability;
use crate::check::{Checked, Malformed};
use crate::trigger::TriggerEvent;

/// Only the spell a trigger is about has its creature types noted: they are known even after it has
/// left the stack.
pub(in crate::check) const fn notes_type_of(
    ability: &Ability,
    objects: &crate::Objects,
) -> Checked {
    if ability.trigger().is_some() && matches!(objects, crate::Objects::TriggeredOn) {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "ChoiceEffect::NoteUnnotedTypeOf of anything but the object a triggered ability is about",
        ))
    }
}

/// Only a triggered ability notes a creature type: as its source leaves, it carries the types
/// noted so far in its trigger information, which no other ability has.
pub(in crate::check) const fn notes_creature_type(ability: &Ability) -> Checked {
    if ability.trigger().is_some() {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "noting a creature type in anything but a triggered ability",
        ))
    }
}

/// "Those kinds of counters" are the kinds that a "one or more counters are put on" trigger's
/// event put, which only such a trigger carries.
pub(in crate::check) const fn triggered_counter_kinds(ability: &Ability) -> Checked {
    match ability.trigger() {
        Some(trigger)
            if trigger.batched && matches!(trigger.event, TriggerEvent::CountersPut(_)) =>
        {
            Ok(())
        }
        _ => Err(Malformed::TriggeredCounterKinds),
    }
}
