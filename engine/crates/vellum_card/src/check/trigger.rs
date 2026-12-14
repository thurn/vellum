//! Trigger shapes supported by the rules engine.

use crate::ability::{Ability, Limit};
use crate::filter::Filter;
use crate::trigger::{Declared, Subject, TriggerEvent};

use super::{Checked, Malformed};

/// "For the first time each turn" needs a trigger whose first time the game records
/// ([`crate::Trigger::takes_first_time`]). A simultaneous zone-change trigger needs a subject that can describe several objects. A
/// counters-put trigger's "one or more" is about the counters, so any subject may have it.
pub(super) const fn check(ability: &Ability) -> Checked {
    let Some(trigger) = ability.trigger() else {
        return Ok(());
    };
    if matches!(ability.limit(), Limit::FirstTimeEachTurn) && !trigger.takes_first_time() {
        return Err(Malformed::FirstTime);
    }
    if let TriggerEvent::Acts(acts) = trigger.event
        && (!acts.is_one_kind()
            || (acts.has(crate::Act::DayNightChanges)
                && !matches!(trigger.whose, crate::Players::EachPlayer)))
    {
        return Err(Malformed::Acts);
    }
    if matches!(trigger.event, TriggerEvent::Expends(0)) {
        return Err(Malformed::Expends);
    }
    if let TriggerEvent::AttacksWith(declared) = trigger.event
        && matches!(trigger.subject, Subject::A(_) | Subject::Another(_))
        && !matches!(declared, Declared::ALONE)
    {
        return Err(Malformed::AttacksWithFilter);
    }
    if let TriggerEvent::CountersPut(_) = trigger.event {
        return if trigger.batched && trigger.delayed {
            Err(Malformed::BatchedTrigger)
        } else {
            Ok(())
        };
    }
    if let TriggerEvent::Discards = trigger.event {
        return if trigger.batched
            && (trigger.delayed || !matches!(trigger.subject, Subject::A(Filter::Any)))
        {
            Err(Malformed::BatchedTrigger)
        } else {
            Ok(())
        };
    }
    if trigger.batched
        && (trigger.delayed
            || !matches!(trigger.subject, Subject::A(_) | Subject::Another(_))
            || !matches!(
                trigger.event,
                TriggerEvent::Dies | TriggerEvent::Leaves | TriggerEvent::PutIntoGraveyard { .. }
            ))
    {
        return Err(Malformed::BatchedTrigger);
    }
    Ok(())
}
