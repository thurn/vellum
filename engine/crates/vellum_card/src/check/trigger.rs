//! Trigger shapes supported by the rules engine.

use crate::ability::{Ability, Behavior, Limit};
use crate::continuous::Duration;
use crate::counter::CounterKind;
use crate::effect::{Branches, Effect, Objects};
use crate::filter::Filter;
use crate::ids::{Zone, ZoneSet};
use crate::trigger::{Acts, Dealing, DealtTo, Declared, Subject, TriggerEvent};

use super::{Checked, Malformed};

/// "Do this only once each turn" needs an action its controller may take or decline
/// ([`offers_choice`]). "For the first time each turn" needs a trigger whose first time the game records
/// ([`crate::Ability::records_first_time`]). A simultaneous zone-change trigger needs a subject that can describe several objects. A
/// counters-put trigger's "one or more" is about the counters, so any subject may have it.
#[allow(
    clippy::too_many_lines,
    reason = "checks each trigger shape in one pass"
)]
pub(super) const fn check(ability: &Ability) -> Checked {
    let Some(trigger) = ability.trigger() else {
        return Ok(());
    };
    if matches!(
        trigger.event,
        TriggerEvent::Draws(
            crate::Draws::FromCyclingOtherNonland | crate::Draws::FirstExceptDrawStepFirst
        )
    ) {
        return Err(Malformed::NotYet(
            "a trigger on draws that only a replacement names",
        ));
    }
    if matches!(ability.limit(), Limit::FirstTimeEachTurn) && !ability.records_first_time() {
        return Err(Malformed::FirstTime);
    }
    if matches!(ability.limit(), Limit::DoOnceEachTurn)
        && !matches!(ability.body(), Behavior::Data(effect) if offers_choice(effect))
    {
        return Err(Malformed::DoOnceWithoutChoice);
    }
    if let TriggerEvent::Acts(acts) = trigger.event
        && (!acts.is_one_kind()
            || (acts.has(crate::Act::DayNightChanges)
                && !matches!(trigger.whose, crate::Players::EachPlayer)))
    {
        return Err(Malformed::Acts);
    }
    if let Err(malformed) = measured_damage(trigger.event) {
        return Err(malformed);
    }
    if let Err(malformed) = that_phase(trigger) {
        return Err(malformed);
    }
    if let Err(malformed) = chosen_value(trigger) {
        return Err(malformed);
    }
    if trigger.cancel_cost.is_some() && !waits_for_a_step(trigger) {
        return Err(Malformed::NotYet(
            "`Trigger::cancelable_by` of a trigger other than a delayed one on the next such step",
        ));
    }
    // The card is in its owner's graveyard, or exiled instead, once it has been cycled or
    // discarded.
    if matches!(
        trigger.event,
        TriggerEvent::Cycles | TriggerEvent::Discards | TriggerEvent::DiscardedByOpponent
    ) && matches!(trigger.subject, Subject::This)
        && !(ability.zones()).includes(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
    {
        return Err(Malformed::CycledThis);
    }
    if let Err(malformed) = returned_by_this(trigger) {
        return Err(malformed);
    }
    if matches!(trigger.event, TriggerEvent::Expends(0)) {
        return Err(Malformed::Expends);
    }
    if matches!(trigger.event, TriggerEvent::IsDealtDamageAtLeast(0)) {
        return Err(Malformed::DealtAtLeast);
    }
    if let TriggerEvent::AttacksWith(declared) = trigger.event
        && matches!(trigger.subject, Subject::A(_) | Subject::Another(_))
        && !matches!(declared, Declared::ALONE)
    {
        return Err(Malformed::AttacksWithFilter);
    }
    // One pair of a block may match a filter on both sides, and the ability carries only one side.
    if matches!(trigger.event, TriggerEvent::BlocksOrBecomesBlockedOnce)
        && (trigger.delayed || !matches!(trigger.subject, Subject::This | Subject::AttachedTo))
    {
        return Err(Malformed::NotYet(
            "\"[a kind of creature] blocks or becomes blocked by one or more creatures\"",
        ));
    }
    if let Err(malformed) = named_by_the_event(trigger) {
        return Err(malformed);
    }
    if let Some(checked) = one_permanents_counters(trigger) {
        return checked;
    }
    // It is about several of the permanents a filter describes, and never one of them, or about
    // any permanent or player.
    if let TriggerEvent::CountersPutOnAny(_) | TriggerEvent::CountersPutAnywhere = trigger.event {
        return if trigger.batched
            && !trigger.delayed
            && matches!(trigger.subject, Subject::A(_) | Subject::Another(_))
        {
            Ok(())
        } else {
            Err(Malformed::BatchedTrigger)
        };
    }
    // Only what an opponent causes is matched together for a delayed ability.
    if trigger.event.is_discard() {
        let waits = trigger.delayed && matches!(trigger.event, TriggerEvent::Discards);
        return if trigger.batched && (waits || !matches!(trigger.subject, Subject::A(_))) {
            Err(Malformed::BatchedTrigger)
        } else {
            Ok(())
        };
    }
    if trigger.delayed
        && matches!(
            trigger.event,
            TriggerEvent::LeavesWithoutDying | TriggerEvent::ReturnedToHand
        )
    {
        return Err(Malformed::NotYet(
            "a delayed \"leaves without dying\" or \"is returned to hand\"",
        ));
    }
    // Each tap is matched by itself, so only the limit keeps "one or more" to one trigger for all
    // that one instruction taps (see CR 603.2c): "An ability triggers only once each time its
    // trigger event occurs."
    if trigger.batched
        && matches!(trigger.event, TriggerEvent::Taps)
        && !ability.is_once_each_turn()
    {
        return Err(Malformed::BatchedTaps);
    }
    if !exiles_looked_back_on(trigger) {
        return Err(Malformed::BatchedTrigger);
    }
    if !batches(trigger) {
        return Err(Malformed::BatchedTrigger);
    }
    Ok(())
}

/// "A permanent entering causes a triggered ability to trigger" keeps the ability and not the
/// permanent, so no filter can say which permanent. "Attacks one or more planeswalkers you
/// control" says nothing of which creatures attack, or of how many.
const fn named_by_the_event(trigger: &crate::Trigger) -> Checked {
    if let TriggerEvent::AbilityTriggers {
        cause: crate::Cause::Entering,
    } = trigger.event
        && (trigger.delayed || !matches!(trigger.subject, Subject::A(Filter::Any)))
    {
        return Err(Malformed::NotYet(
            "\"[a kind of permanent] entering causes a triggered ability to trigger\"",
        ));
    }
    if let TriggerEvent::PlayerAttacks(declared) | TriggerEvent::AttacksWith(declared) =
        trigger.event
        && declared.is_at_your_planeswalkers()
        && (matches!(trigger.event, TriggerEvent::AttacksWith(_))
            || !matches!(trigger.subject, Subject::A(Filter::Any))
            || declared.number() != 1
            || declared.is_exact()
            || declared.is_at_you()
            || declared.per_player())
    {
        return Err(Malformed::NotYet(
            "\"attacks one or more planeswalkers you control\" with a count or kind of attacker",
        ));
    }
    super::attacked_opponents::check(trigger)
}

/// "When an exiled card enters under your control this way" is written only as
/// [`crate::Trigger::returned_by_this`]: the return makes it trigger, and reads its player alone
/// (see CR 603.7b).
const fn returned_by_this(trigger: &crate::Trigger) -> Checked {
    if !matches!(trigger.event, TriggerEvent::ReturnedByThis) {
        return Ok(());
    }
    let restricted =
        trigger.until.is_some() || trigger.batched || trigger.next_turn || trigger.this_turn;
    if trigger.delayed && !restricted && matches!(trigger.subject, Subject::A(Filter::Any)) {
        Ok(())
    } else {
        Err(Malformed::ReturnedByThis)
    }
}

/// Whether a trigger that says "one or more" listens for an event several objects share, about
/// objects a filter describes. Some events are only said of "one or more" of them.
const fn batches(trigger: &crate::Trigger) -> bool {
    // "Becomes blocked by one or more" is about one attacker, however many block it.
    if trigger.batched && matches!(trigger.event, TriggerEvent::BecomesBlocked { by: Some(_) }) {
        return !trigger.delayed && matches!(trigger.subject, Subject::This | Subject::AttachedTo);
    }
    if !trigger.batched {
        return !matches!(
            trigger.event,
            TriggerEvent::UntapsInUntapStep
                | TriggerEvent::DiesTotalingPower
                | TriggerEvent::BecomeTargetOfActivatedAbility
                | TriggerEvent::MillsBatch
        );
    }
    !trigger.delayed
        && (matches!(trigger.subject, Subject::A(_) | Subject::Another(_))
            // "Whenever this creature and/or one or more other ... enter".
            || (trigger.is_batched_entry() && matches!(trigger.subject, Subject::ThisOr(_))))
        && matches!(
            trigger.event,
            TriggerEvent::Enters
                | TriggerEvent::EntersFromOrCastFrom(_)
                | TriggerEvent::Dies
                | TriggerEvent::DiesOrExiled
                | TriggerEvent::Leaves
                | TriggerEvent::LeavesWithoutDying
                | TriggerEvent::ReturnedToHand
                | TriggerEvent::Sacrifices
                | TriggerEvent::PutIntoGraveyard { .. } | TriggerEvent::PutIntoGraveyardFrom(_)
                | TriggerEvent::PutIntoLibrary
                | TriggerEvent::MillsBatch
                | TriggerEvent::LeavesGraveyard
                | TriggerEvent::PutIntoExile { .. }
                | TriggerEvent::PermanentOrCardPutIntoExile { .. }
                | TriggerEvent::BecomesTapped
                | TriggerEvent::Taps
                | TriggerEvent::DealtExcessNoncombatDamage
                | TriggerEvent::IsDealtDamage {
                    to: crate::DamageTaker::Player | crate::DamageTaker::PlayerBySource,
                    ..
                }
                | TriggerEvent::UntapsInUntapStep
                | TriggerEvent::DiesTotalingPower
                | TriggerEvent::Blocks { what: None } | TriggerEvent::BecomeTargetOfActivatedAbility
                | TriggerEvent::AttacksAndIsntBlocked
        )
        && (!trigger.is_batched_entry() || matches!(trigger.whose, crate::Players::EachPlayer))
        // Only the active player's own permanents are "yours" to untap (see CR 502.3).
        && (!matches!(trigger.event, TriggerEvent::UntapsInUntapStep)
            || (matches!(trigger.whose, crate::Players::You)
                && matches!(trigger.subject, Subject::A(_))))
}

/// Whether the event a delayed ability waits for is about the object it carries: something that
/// object does, or the death of a creature it dealt damage to
/// ([`Filter::DEALT_DAMAGE_BY_CARRIED`]).
pub(super) const fn watches_carried(trigger: &crate::Trigger) -> bool {
    match trigger.subject {
        Subject::Carried(_) => true,
        Subject::A(filter) => filter.reads_damaged_by_carried(),
        Subject::This
        | Subject::AttachedTo
        | Subject::AttackingYouOrYourPlaneswalkers
        | Subject::Another(_)
        | Subject::ThisOr(_) => false,
    }
}

/// Whether a delayed ability watches a carried object deal damage, as "whenever it deals combat
/// damage to a player this turn" does. Its number is the damage, so it can carry no other.
pub(super) const fn counts_damage(trigger: &crate::Trigger) -> bool {
    matches!(
        trigger.event,
        TriggerEvent::DealsDamage { .. } | TriggerEvent::IsDealtDamage { .. }
    ) && matches!(trigger.subject, Subject::Carried(_))
}

/// Whether an ability that carries what it watches may last as long as `trigger` says: this turn,
/// this combat, or "until your next turn, whenever either of those creatures deals combat damage".
pub(super) const fn carries_until(trigger: &crate::Trigger) -> bool {
    matches!(
        trigger.until,
        Some(Duration::EndOfTurn | Duration::EndOfCombat)
    ) || matches!(trigger.until, Some(Duration::UntilYourNextTurn)) && counts_damage(trigger)
}

/// Whether `trigger` is on a step and lasts "for as long as any of those cards remain exiled"
/// ([`Duration::WhileAnyCarriedExiled`]).
pub(super) const fn while_exiled(trigger: &crate::Trigger) -> bool {
    matches!(trigger.until, Some(Duration::WhileAnyCarriedExiled))
        && matches!(trigger.event, TriggerEvent::Step(_))
        && trigger.alternative.is_none()
}

/// Whether `objects`, [`Objects::Carried`] or [`Objects::CarriedYouControl`], are what the trigger
/// of `ability` leaves it: what a delayed ability was made to carry, the attackers of "whenever
/// you attack", the creatures of "whenever one or more ... deal combat damage" or of "whenever ...
/// blocks or becomes blocked by one or more creatures", the creature that "blocks or becomes blocked
/// by a creature", the Aura or
/// Equipment that became attached, the permanents that a spell cast targets, every permanent of "whenever one
/// or more ... enter", or every card of "whenever one or more ... are put into exile".
pub(super) const fn carried(ability: &Ability, objects: &Objects) -> Checked {
    if matches!(objects, Objects::Carried)
        && (super::prevention::offers_damage(ability)
            || super::prevention::puts_prevented_counters(ability))
    {
        return Ok(());
    }
    let Some(trigger) = ability.trigger() else {
        return Err(Malformed::Carried);
    };
    if trigger.delayed
        || matches!(
            trigger.event,
            TriggerEvent::PlayerAttacks(_)
                | TriggerEvent::BecomesAttached { .. }
                | TriggerEvent::CombatDamageBatch
        )
        || trigger.reads_targets_of_a_cast()
        // The creatures that dealt the damage, not only those still yours.
        || ((matches!(
            trigger.event,
            TriggerEvent::CombatDamageBatchOrBattle
                | TriggerEvent::OpponentsHitTogether
                | TriggerEvent::BlocksOrBecomesBlockedOnce
                // The creature that blocked or was blocked, beside the one on the other side.
                | TriggerEvent::BlocksOrBecomesBlocked { .. }
        ) || trigger.is_batched_entry()
            || trigger.is_batched_exile()
            || trigger.is_batched_dies())
            && matches!(objects, Objects::Carried))
    {
        Ok(())
    } else {
        Err(Malformed::Carried)
    }
}

/// Whether a trigger on cards put into exile is one `vellum_rules`' look-back matcher reads: about
/// the cards of one event together, as they leave a library, a graveyard or the battlefield, about
/// the cards of one event from any zone, about each permanent apart as it leaves the battlefield, or
/// about the permanent itself as it does. Only a library or a graveyard is "yours". True of every other trigger.
const fn exiles_looked_back_on(trigger: &crate::Trigger) -> bool {
    const LOOKED_BACK: ZoneSet = ZoneSet::BATTLEFIELD
        .union(ZoneSet::GRAVEYARD)
        .union(ZoneSet::LIBRARY);
    if let TriggerEvent::PutIntoExile { from }
    | TriggerEvent::PermanentOrCardPutIntoExile { from } = trigger.event
    {
        // Or about this permanent alone as it leaves the battlefield, "when this is put into
        // exile from the battlefield" (Urza's Sylex).
        (trigger.batched
            || matches!(trigger.subject, Subject::This) && ZoneSet::BATTLEFIELD.includes(from)
            || is_each_exiled(trigger))
            && !from.is_empty()
            && (LOOKED_BACK.includes(from) || from.is_all_but_exile())
            && (matches!(trigger.whose, crate::Players::EachPlayer)
                || !from.contains(Zone::Battlefield))
    } else {
        true
    }
}

/// Whether it is "whenever a creature is exiled from the battlefield", about each permanent apart
/// ([`crate::Trigger::exiled_from_battlefield`]).
const fn is_each_exiled(trigger: &crate::Trigger) -> bool {
    !trigger.batched
        && !trigger.delayed
        && matches!(trigger.subject, Subject::A(_) | Subject::Another(_))
        && matches!(trigger.event, TriggerEvent::PermanentOrCardPutIntoExile { from }
            if ZoneSet::BATTLEFIELD.includes(from))
}

/// "If it entered from your graveyard or you cast it from your graveyard" is about the permanent
/// that entered: it is the whole intervening "if" of an enters trigger.
pub(super) const fn entered_or_cast(ability: &Ability) -> Checked {
    let whole = match ability.condition() {
        Some(condition) => condition.settled_by_event(),
        None => false,
    };
    let enters = match ability.trigger() {
        Some(trigger) => matches!(trigger.event, TriggerEvent::Enters) && !trigger.batched,
        None => false,
    };
    if whole && enters {
        Ok(())
    } else {
        Err(Malformed::EnteredOrCast)
    }
}

/// Whether a trigger about the counters put on one permanent has a shape the engine matches: "one or
/// more" is about the counters, so any subject may have it, and a number that is reached is at least
/// one. `None` for any other trigger.
const fn one_permanents_counters(trigger: &crate::Trigger) -> Option<Checked> {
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
pub(super) const fn first_counters(ability: &Ability, objects: &Objects) -> Checked {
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
pub(super) const fn first_counters_of_kind(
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

/// "If you chose a creature other than [this] as your Ring-bearer" is about the choice of the
/// temptation that made the ability trigger: it is the whole intervening "if" of a "whenever the
/// Ring tempts you" trigger.
pub(super) const fn chose_other_ring_bearer(ability: &Ability) -> Checked {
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

/// "If that spell's mana cost or that ability's activation cost contains {X}" is about the spell
/// cast or the ability activated: it is the whole intervening "if" of an ability whose every event
/// is a cast or an activation that uses the stack.
pub(super) const fn activation_cost_has_x(ability: &Ability) -> Checked {
    let whole = match ability.condition() {
        Some(condition) => condition.settled_by_event(),
        None => false,
    };
    let mut event = ability.trigger();
    let mut matches = whole && event.is_some();
    while let Some(trigger) = event {
        matches = matches
            && if let TriggerEvent::Acts(acts) = trigger.event {
                acts.within(Acts::ACTIVATIONS)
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
pub(super) const fn activation_cost_has_tap(ability: &Ability) -> Checked {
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

/// "Double the value of X" is of the spell whose casting made the ability trigger.
pub(super) const fn doubles_x(ability: &Ability, spells: &Objects) -> Checked {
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
pub(super) const fn sets_x(ability: &Ability, target: &Objects) -> Checked {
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
pub(super) const fn exploited_by_this(ability: &Ability) -> Checked {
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
pub(super) const fn entered_with_this_ability(ability: &Ability) -> Checked {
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

/// What a delayed trigger may say of a value chosen by the resolution that made it. "With the
/// chosen name" ([`crate::Trigger::with_the_chosen_name`]) is said only of a granted trigger on
/// dealing damage. "Of that type" ([`crate::Trigger::of_the_chosen_type`]) is said only of a delayed trigger on casting a
/// spell: the matcher asks the type of the spell cast, and the number that the delayed ability
/// carries says which type.
const fn chosen_value(trigger: &crate::Trigger) -> Checked {
    // `vellum_rules`' matcher of delayed triggers reads the name of the event's object, which is
    // the trigger's subject only where the event names no other object.
    if trigger.chosen_name
        && !(trigger.delayed
            && trigger.until.is_some()
            && trigger.alternative.is_none()
            && matches!(trigger.subject, Subject::A(_) | Subject::Another(_))
            && matches!(
                trigger.event,
                TriggerEvent::DealsDamage {
                    to: DealtTo::Player | DealtTo::PlayerOrPlaneswalker | DealtTo::Anything,
                    at_least: None,
                    ..
                }
            ))
    {
        return Err(Malformed::NotYet(
            "\"with the chosen name\" of a trigger other than a granted one on dealing damage",
        ));
    }
    if trigger.chosen_type
        && !(trigger.delayed
            && trigger.until.is_none()
            && trigger.alternative.is_none()
            && matches!(trigger.subject, Subject::A(_))
            && matches!(trigger.event, TriggerEvent::Casts))
    {
        return Err(Malformed::NotYet(
            "\"of that type\" of a trigger other than a delayed one on casting a spell",
        ));
    }
    Ok(())
}

/// Whether `trigger` is a delayed one that happens once, at the beginning of a step.
const fn waits_for_a_step(trigger: &crate::Trigger) -> bool {
    trigger.delayed
        && trigger.until.is_none()
        && trigger.alternative.is_none()
        && !trigger.exact_turn
        && !trigger.that_phase
        && matches!(trigger.event, TriggerEvent::Step(_))
}

/// "At the beginning of that combat" is written only as
/// [`crate::Trigger::beginning_of_that_combat`]: the phase added is the one a delayed ability of
/// this turn is made to wait for. The ability carries the phase in the place of a number, so its
/// [`crate::Effect::Delay`] carries no other.
const fn that_phase(trigger: &crate::Trigger) -> Checked {
    if !trigger.that_phase
        || (trigger.delayed
            && trigger.this_turn
            && trigger.until.is_none()
            && !trigger.next_turn
            && !trigger.exact_turn
            && matches!(trigger.whose, crate::Players::EachPlayer)
            && matches!(
                trigger.event,
                TriggerEvent::Step(crate::TurnStep::BeginningOfCombat)
            ))
    {
        Ok(())
    } else {
        Err(Malformed::NotYet(
            "\"that phase\" of a trigger other than a delayed one on the beginning of combat",
        ))
    }
}

/// Only a triggered ability notes a creature type: as its source leaves, it carries the types
/// noted so far in its trigger information, which no other ability has.
pub(super) const fn notes_creature_type(ability: &Ability) -> Checked {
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
pub(super) const fn triggered_counter_kinds(ability: &Ability) -> Checked {
    match ability.trigger() {
        Some(trigger)
            if trigger.batched && matches!(trigger.event, TriggerEvent::CountersPut(_)) =>
        {
            Ok(())
        }
        _ => Err(Malformed::TriggeredCounterKinds),
    }
}

impl super::Scope<'_> {
    /// "During any turn you put a lore counter on this Saga"
    /// ([`crate::Condition::PutCounterThisTurn`]): the engine keeps who put lore counters on a
    /// Saga, and nothing of other counters.
    pub(super) const fn put_counter(
        self,
        players: &crate::Players,
        objects: &Objects,
        kind: crate::CounterKind,
    ) -> Checked {
        if matches!(kind, crate::CounterKind::Lore) && matches!(objects, Objects::This) {
            self.players(players)
        } else {
            Err(Malformed::PutCounter)
        }
    }
}

/// Whether `effect` offers its controller an action to take or decline: an `Effect::May`, an
/// `Effect::MayPay`, an `Effect::MayPayAnyCounters` or an `Effect::MayCast`, alone or among the instructions of a
/// sequence or a branch of an "if".
const fn offers_choice(effect: &Effect) -> bool {
    if matches!(
        effect,
        Effect::May { .. }
            | Effect::Choose { optional: true, .. }
            | Effect::MayPay { .. }
            | Effect::MayPayUpTo { .. }
            | Effect::MayPayAnyTimes { .. }
            | Effect::MayPayBoundedX { .. }
            | Effect::MayPayAnyCounters { .. }
            | Effect::MayPayAnyLife { .. }
            | Effect::MayCast { .. }
            | Effect::MayCastUpTo { .. }
    ) {
        return true;
    }
    match effect.branches() {
        Branches::Sequence(effects) | Branches::OneOf(effects) => {
            let mut i = 0;
            while i < effects.len() {
                if offers_choice(&effects[i]) {
                    return true;
                }
                i += 1;
            }
            false
        }
        Branches::If {
            then, otherwise, ..
        } => {
            offers_choice(then) || matches!(otherwise, Some(otherwise) if offers_choice(otherwise))
        }
        Branches::May(_)
        | Branches::Unless(..)
        | Branches::ForEachPlayer(_)
        | Branches::FirstWilling(..)
        | Branches::ForEachObject(_)
        | Branches::Repeat { .. }
        | Branches::Within(_)
        | Branches::Table(..)
        | Branches::Flips(_)
        | Branches::Single => false,
    }
}

/// "Deals N or more damage" and "deals damage equal to that creature's toughness", of the damage
/// the engine can measure so.
const fn measured_damage(event: TriggerEvent) -> Checked {
    // The total of what a source deals at one time names no one recipient. A player is dealt one
    // amount by a source at one time, and any damage at all is all that "one or more creatures" asks.
    if let TriggerEvent::DealsDamage {
        at_least: Some(n),
        to,
        ..
    } = event
        && (n == 0
            || !(matches!(to, DealtTo::Anything | DealtTo::Player)
                || (n == 1 && matches!(to, DealtTo::Permanent(_)))))
    {
        return Err(Malformed::NotYet(
            "\"deals N or more damage\" to a permanent, or of 0",
        ));
    }
    // What a stack of tokens is dealt in combat is one amount for all of them, so only noncombat
    // damage is compared with a toughness.
    if let TriggerEvent::DealsDamage {
        exactly_toughness: true,
        dealing,
        to,
        at_least,
    } = event
        && !matches!(
            (dealing, to, at_least),
            (Dealing::Noncombat, DealtTo::Permanent(_), None)
        )
    {
        return Err(Malformed::NotYet(
            "damage equal to a toughness other than noncombat damage to a permanent",
        ));
    }
    Ok(())
}

/// Whether `trigger` waits for "that player's next [step]" or for the next spell that player casts
/// ([`crate::effect::build::delay_about`]), which happens once and needs no duration.
const fn next_of_theirs(trigger: &crate::Trigger) -> bool {
    matches!(trigger.event, TriggerEvent::Step(_) | TriggerEvent::Casts)
        // The ability carries the player, so it can carry no chosen value.
        && !trigger.chosen_type
        && trigger.alternative.is_none()
        && !trigger.next_turn
        && !trigger.exact_turn
        && !trigger.this_turn
}

/// Whether `ability` of `face` is a delayed ability with a duration, or one for the next step
/// or the next spell of a player ([`next_of_theirs`]), which
/// [`crate::Effect::GrantTrigger`] gives a player: one of the face's own, written with
/// [`crate::Trigger::until`]. It is about a player the instruction names exactly when its
/// trigger says "that player" (`about_a_player`). With a duration that is of damage dealt to a
/// player: the matcher of delayed triggers compares no other event's player for one.
pub(super) const fn granted(
    face: &crate::Face,
    ability: crate::AbilityIx,
    about_a_player: bool,
) -> Checked {
    if ability.index() < face.abilities.len()
        && matches!(
            face.abilities[ability.index()].trigger(),
            Some(t) if t.delayed
                && (t.until.is_some() || (about_a_player && next_of_theirs(t)))
                && about_a_player == matches!(t.whose, crate::Players::ThatPlayer)
                && (!about_a_player
                    || t.until.is_none()
                    || matches!(
                        t.event,
                        TriggerEvent::DealsDamage {
                            to: DealtTo::Player,
                            at_least: None,
                            ..
                        }
                    )
                    || (matches!(t.event, TriggerEvent::PlayerLoses)
                        && matches!(t.until, Some(Duration::WhilePlayerHas(_)))))
                // Nothing is remembered for it to watch: `Effect::Delay` does that.
                && !watches_carried(t)
                && !matches!(
                    t.until,
                    Some(
                        Duration::WhileAttached
                            | Duration::WhileSource(_)
                            | Duration::EndOfCombat
                            | Duration::ControllersNextCombat
                            | Duration::UntilAnotherExiledWithThis
                            | Duration::UntilThisCardCastFromExile
                            | Duration::UntilNextEndStep
                            | Duration::EndOfTheirNextTurn
                            | Duration::UntilTheirNextEndStep
                            | Duration::UntilTheirNextTurn(_)
                            | Duration::WhileMonarch(_)
                            | Duration::DuringTheirNextTurn
                            | Duration::WhileAffectedHas(_)
                            | Duration::WhileAffectedTapped
                            | Duration::WhileAffectedMatches(_)
                            | Duration::WhileAttachedToIt(_)
                            | Duration::UntilTurnedFaceDown
                            | Duration::WhileAnyCarriedExiled
                    )
                )
                && (!matches!(t.until, Some(Duration::WhilePlayerHas(_)))
                    || (about_a_player && matches!(t.event, TriggerEvent::PlayerLoses)))
        )
    {
        Ok(())
    } else {
        Err(Malformed::Delayed)
    }
}
