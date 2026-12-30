//! Where a definition may compare with [`StatValue::TriggeringPower`]: only the matcher of a
//! blocking trigger passes that number, to the filter of the opposing creature. Every other
//! filter is refused by the checks of its own reader, and a trigger's filters are refused here.

use super::{Checked, Malformed};
use crate::filter::{Filter, StatValue};
use crate::trigger::{Subject, Trigger, TriggerEvent};

const REFUSED: Malformed = Malformed::StatValue(StatValue::TriggeringPower);

/// Checks the filters of `trigger`'s subject and event, and of its alternative.
#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "no other event passes this number or holds a filter of its own"
)]
pub(super) const fn check(trigger: &Trigger) -> Checked {
    if let Subject::A(filter)
    | Subject::Another(filter)
    | Subject::ThisOr(filter)
    | Subject::Carried(filter) = trigger.subject
        && filter.reads_triggering_power()
    {
        return Err(REFUSED);
    }
    if let Some(other) = trigger.alternative
        && let Err(malformed) = check(other)
    {
        return Err(malformed);
    }
    match trigger.event {
        TriggerEvent::Blocks { what: Some(filter) }
        | TriggerEvent::BecomesBlocked { by: Some(filter) }
        | TriggerEvent::BlocksOrBecomesBlocked { by: Some(filter) } => opposing(filter),
        TriggerEvent::AttacksWithOther(filter)
        | TriggerEvent::AttacksWithAtLeast(_, filter)
        | TriggerEvent::ExploitsMatching(filter)
        | TriggerEvent::BecomesTargetOfSpellOf(filter)
        | TriggerEvent::BecomesTargetOfSpellPermanentOf(filter)
        | TriggerEvent::BecomesTargetOfAbilityOf(filter)
        | TriggerEvent::GainsLifeFromSpell(filter)
        | TriggerEvent::CombatDamageToPlayersTogether(filter)
        | TriggerEvent::PermanentState { filter, .. }
            if filter.reads_triggering_power() =>
        {
            Err(REFUSED)
        }
        _ => Ok(()),
    }
}

/// The opposing creature's filter, which is passed one number, so it holds no other value or
/// chosen value beside this one.
const fn opposing(filter: &Filter) -> Checked {
    if !filter.reads_triggering_power() {
        Ok(())
    } else if filter.stat_values() > 1 {
        Err(Malformed::TwoStatValues)
    } else if filter.chosen_values() > 0 {
        Err(Malformed::ChosenValues)
    } else {
        Ok(())
    }
}
