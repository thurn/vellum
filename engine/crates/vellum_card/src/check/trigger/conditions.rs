//! The checks of the intervening "if"s that only some triggers may ask.

use crate::ability::Ability;
use crate::counter::CounterKind;
use crate::effect::Objects;
use crate::trigger::{Acts, TriggerEvent};

use super::super::{Checked, Malformed};

/// Whether a trigger about the counters put on one permanent has a shape the engine matches: "one or
/// more" is about the counters, so any subject may have it, and a number that is reached is at least
/// one. `None` for any other trigger.
pub(super) const fn one_permanents_counters(trigger: &crate::Trigger) -> Option<Checked> {
    if let TriggerEvent::CountersPut(_) | TriggerEvent::CountersRemoved(_) = trigger.event {
        return Some(if trigger.batched && trigger.delayed {
            Err(Malformed::BatchedTrigger)
        } else {
            Ok(())
        });
    }
    if let TriggerEvent::CounterThreshold { threshold, .. } = trigger.event {
        return Some(if threshold > 0 && trigger.batched && !trigger.delayed {
            Ok(())
        } else {
            Err(Malformed::CounterThreshold)
        });
    }
    None
}

/// "If it's the first time counters have been put on that creature this turn" is about the
/// placement that made the ability trigger: it is the whole intervening "if" of a counters-put
/// trigger, and names the permanent the counters were put on.
pub(in crate::check) const fn first_counters(ability: &Ability, objects: &Objects) -> Checked {
    let whole = match ability.condition() {
        Some(condition) => condition.settled_by_event(),
        None => false,
    };
    let counters_put = match ability.trigger() {
        Some(trigger) => matches!(trigger.event, TriggerEvent::CountersPut(_)),
        None => false,
    };
    if whole && counters_put && matches!(objects, Objects::TriggeredOn) {
        Ok(())
    } else {
        Err(Malformed::FirstCounters)
    }
}

/// [`first_counters`] of one kind of counter: +1/+1 counters, the only kind whose placements a
/// permanent is marked for.
pub(in crate::check) const fn first_counters_of_kind(
    ability: &Ability,
    objects: &Objects,
    kind: CounterKind,
) -> Checked {
    if matches!(kind, CounterKind::PlusOne) {
        first_counters(ability, objects)
    } else {
        Err(Malformed::FirstCounters)
    }
}

/// "If it was attacking or blocking alone" is about the creature whose death made the ability
/// trigger, read just before it left: it is the whole intervening "if" of a dies trigger.
pub(in crate::check) const fn fought_alone(ability: &Ability, objects: &Objects) -> Checked {
    let whole = match ability.condition() {
        Some(condition) => condition.settled_by_event(),
        None => false,
    };
    let dies = match ability.trigger() {
        Some(trigger) => matches!(trigger.event, TriggerEvent::Dies) && !trigger.batched,
        None => false,
    };
    if whole && dies && matches!(objects, Objects::TriggeredOn) {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "Condition::FoughtAlone anywhere but as the whole `only_if` of a trigger on a creature dying",
        ))
    }
}

/// "If it wasn't sacrificed" is about the permanent whose death made the ability trigger, and the
/// rules say why it moves only as it leaves: it is the whole intervening "if" of an ability that
/// triggers on each death.
pub(in crate::check) const fn sacrificed(ability: &Ability, objects: &Objects) -> Checked {
    let whole = match ability.condition() {
        Some(condition) => condition.settled_by_event(),
        None => false,
    };
    let each_death = match ability.trigger() {
        Some(trigger) => {
            matches!(trigger.event, TriggerEvent::Dies)
                && trigger.alternative.is_none()
                && !trigger.batched
                && !trigger.delayed
        }
        None => false,
    };
    if whole && each_death && matches!(objects, Objects::TriggeredOn) {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "Condition::Sacrificed anywhere but as the whole `only_if` of an ability that triggers as each permanent dies",
        ))
    }
}

/// "If you chose a creature other than [this] as your Ring-bearer" is about the choice of the
/// temptation that made the ability trigger: it is the whole intervening "if" of a "whenever the
/// Ring tempts you" trigger.
pub(in crate::check) const fn chose_other_ring_bearer(ability: &Ability) -> Checked {
    let whole = match ability.condition() {
        Some(condition) => condition.settled_by_event(),
        None => false,
    };
    let tempts = match ability.trigger() {
        Some(trigger) => {
            matches!(trigger.event, TriggerEvent::RingTempts)
                && matches!(trigger.whose, crate::Players::You)
        }
        None => false,
    };
    if whole && tempts {
        Ok(())
    } else {
        Err(Malformed::OtherRingBearer)
    }
}

/// A mana ability is recorded for a trigger only if its cost contains {X}
/// ([`crate::Act::ActivatesManaWithX`]), so a trigger that hears it asks for that.
pub(in crate::check) const fn mana_ability_with_x(ability: &Ability) -> Checked {
    let mut event = ability.trigger();
    while let Some(trigger) = event {
        if let TriggerEvent::Acts(acts) = trigger.event
            && acts.has(crate::Act::ActivatesManaWithX)
            && !matches!(
                ability.condition(),
                Some(crate::Condition::ActivationCostHasX)
            )
        {
            return Err(Malformed::NotYet(
                "a trigger on activating any ability, mana abilities included, without `only_if(&Condition::ActivationCostHasX)`",
            ));
        }
        event = trigger.alternative;
    }
    Ok(())
}

/// "If that spell's mana cost or that ability's activation cost contains {X}" is about the spell
/// cast or the ability activated: it is the whole intervening "if" of an ability whose every event
/// is a cast or an activation that the trigger records.
pub(in crate::check) const fn activation_cost_has_x(ability: &Ability) -> Checked {
    let whole = match ability.condition() {
        Some(condition) => condition.settled_by_event(),
        None => false,
    };
    let mut event = ability.trigger();
    let mut matches = whole && event.is_some();
    while let Some(trigger) = event {
        matches = matches
            && if let TriggerEvent::Acts(acts) = trigger.event {
                acts.within(Acts::RECORDED_ACTIVATIONS)
            } else {
                trigger.event.is_cast()
            };
        event = trigger.alternative;
    }
    if matches {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "Condition::ActivationCostHasX anywhere but as the whole `only_if` of a trigger on casting a spell or activating an ability",
        ))
    }
}

/// [`Condition::ActivationCostHasTap`] asks of the ability whose activation triggered it, so
/// only a trigger on activating an ability may ask it, as its whole intervening "if".
pub(in crate::check) const fn activation_cost_has_tap(ability: &Ability) -> Checked {
    let whole = match ability.condition() {
        Some(condition) => condition.settled_by_event(),
        None => false,
    };
    let mut event = ability.trigger();
    let mut matches = whole && event.is_some();
    while let Some(trigger) = event {
        matches = matches
            && matches!(trigger.event, TriggerEvent::Acts(acts) if acts.within(Acts::ACTIVATIONS));
        event = trigger.alternative;
    }
    if matches {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "Condition::ActivationCostHasTap anywhere but as the whole `only_if` of a trigger on activating an ability",
        ))
    }
}

/// "If another player spent mana to cast it" is about the spell whose casting made the ability
/// trigger: it is the whole intervening "if" of a trigger on your casting a spell, beside whose turn
/// it is ([`Ability::asks_who_assisted`]).
pub(in crate::check) const fn assisted_cast(ability: &Ability) -> Checked {
    let cast = match ability.trigger() {
        Some(trigger) => {
            matches!(trigger.event, TriggerEvent::Casts)
                && matches!(trigger.whose, crate::Players::You)
                && trigger.alternative.is_none()
                && !trigger.delayed
        }
        None => false,
    };
    if cast && ability.asks_who_assisted() {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "Condition::AnotherPlayerSpentManaToCast anywhere but as the whole `only_if` of a trigger on you casting a spell, or the second of two in a `triggers_while` after `Condition::TurnOf`",
        ))
    }
}

/// "Double the value of X" is of the spell whose casting made the ability trigger.
pub(in crate::check) const fn doubles_x(ability: &Ability, spells: &Objects) -> Checked {
    let cast = match ability.trigger() {
        Some(trigger) => trigger.event.is_cast() && trigger.alternative.is_none(),
        None => false,
    };
    if cast && matches!(spells, Objects::TriggeredOn) {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "doubling the X of other than \"that spell\"",
        ))
    }
}

/// "Have the value of X become [value]" is of the spell cast or ability activated that made the
/// ability trigger.
pub(in crate::check) const fn sets_x(ability: &Ability, target: &Objects) -> Checked {
    let mut event = ability.trigger();
    let mut matches = event.is_some();
    while let Some(trigger) = event {
        matches = matches
            && if let TriggerEvent::Acts(acts) = trigger.event {
                acts.within(Acts::ACTIVATIONS)
            } else {
                trigger.event.is_cast()
            };
        event = trigger.alternative;
    }
    if matches && matches!(target, Objects::TriggeredOn) {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "setting the X of other than a triggering cast spell or activated ability",
        ))
    }
}

/// "If it exploited that creature" is about one creature's death, and is known only once the
/// exploit ability has sacrificed it, after the ability has triggered: it is asked in the effect
/// of an ability that triggers on each creature dying, and never as an intervening "if".
pub(in crate::check) const fn exploited_by_this(ability: &Ability) -> Checked {
    let each_death = match ability.trigger() {
        Some(trigger) => {
            matches!(trigger.event, TriggerEvent::Dies)
                && trigger.alternative.is_none()
                && !trigger.batched
                && !trigger.delayed
        }
        None => false,
    };
    if each_death && ability.condition().is_none() {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "Condition::ExploitedByThis outside the effect of an ability that triggers as each creature dies",
        ))
    }
}

/// "If it wasn't put onto the battlefield with this ability" asks about the entering permanent
/// that made this ability trigger, so only an unbatched, non-delayed `TriggerEvent::Enters`
/// ability asks it.
pub(in crate::check) const fn entered_with_this_ability(ability: &Ability) -> Checked {
    let each_entry = match ability.trigger() {
        Some(trigger) => {
            matches!(trigger.event, TriggerEvent::Enters)
                && trigger.alternative.is_none()
                && !trigger.batched
                && !trigger.delayed
        }
        None => false,
    };
    if each_entry {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "Condition::EnteredWithThisAbility outside an ability that triggers as each permanent enters",
        ))
    }
}
