//! What a trigger's event says: which batch or carry what, and whether they can.

use crate::ability::Ability;
use crate::check::{Checked, Malformed};
use crate::continuous::Duration;
use crate::effect::Objects;
use crate::ids::{Zone, ZoneSet};
use crate::trigger::{Subject, TriggerEvent};

/// Whether a trigger that says "one or more" listens for an event several objects share, about
/// objects a filter describes. Some events are only said of "one or more" of them.
pub(super) const fn batches(trigger: &crate::Trigger) -> bool {
    // "Becomes blocked by one or more" is about one attacker, however many block it.
    if trigger.batched && matches!(trigger.event, TriggerEvent::BecomesBlocked { by: Some(_) }) {
        return !trigger.delayed && matches!(trigger.subject, Subject::This | Subject::AttachedTo);
    }
    if trigger.batched
        && matches!(
            trigger.event,
            TriggerEvent::BlocksOrBecomesBlocked { by: Some(_) }
        )
        && matches!(trigger.subject, Subject::This | Subject::AttachedTo)
    {
        return !trigger.delayed;
    }
    // "Blocks one or more" is about one blocker, however many creatures it blocks.
    if trigger.batched && matches!(trigger.event, TriggerEvent::Blocks { what: Some(_) }) {
        return !trigger.delayed && matches!(trigger.subject, Subject::This | Subject::AttachedTo);
    }
    if !trigger.batched {
        // "When this creature phases out" is about one permanent.
        if matches!(trigger.event, TriggerEvent::PhasesOut) {
            return !trigger.delayed && matches!(trigger.subject, Subject::This);
        }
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
        && (trigger.is_of_milled_cards() || matches!(
            trigger.event,
            TriggerEvent::Enters
                | TriggerEvent::EntersFromOrCastFrom(_)
                | TriggerEvent::EntersUnplayed
                | TriggerEvent::EntersFromOutsideHand
                | TriggerEvent::Dies
                | TriggerEvent::DiesOrExiled
                | TriggerEvent::DiesOrPutIntoCommandZone
                | TriggerEvent::Leaves
                | TriggerEvent::LeavesWithoutDying
                | TriggerEvent::ReturnedToHand
                | TriggerEvent::Sacrifices
                | TriggerEvent::PutIntoGraveyard { .. } | TriggerEvent::PutIntoGraveyardFrom(_)
                | TriggerEvent::PutIntoLibrary
                | TriggerEvent::MillsBatch
                | TriggerEvent::PhasesOut
                | TriggerEvent::LeavesGraveyard
                | TriggerEvent::PutIntoExile { .. }
                | TriggerEvent::PermanentOrCardPutIntoExile { .. }
                | TriggerEvent::ExiledFromLibrary { .. }
                | TriggerEvent::ExiledFromHandOrByYou
                | TriggerEvent::BecomesTapped
                | TriggerEvent::Taps
                | TriggerEvent::DealtExcessNoncombatDamage
                | TriggerEvent::IsDealtDamage {
                    to: crate::DamageTaker::Player
                        | crate::DamageTaker::PlayerBySource
                        | crate::DamageTaker::PlayersByController,
                    ..
                }
                | TriggerEvent::UntapsInUntapStep
                | TriggerEvent::DiesTotalingPower
                | TriggerEvent::Fights | TriggerEvent::BecomesBlocked { by: None }
                | TriggerEvent::Blocks { what: None } | TriggerEvent::BecomeTargetOfActivatedAbility
                | TriggerEvent::AttacksAndIsntBlocked
        ))
        && (!trigger.is_batched_entry() || matches!(trigger.whose, crate::Players::EachPlayer))
        // Only the active player's own permanents are "yours" to untap (see CR 502.3).
        && (!matches!(trigger.event, TriggerEvent::UntapsInUntapStep)
            || (matches!(trigger.whose, crate::Players::You)
                && matches!(trigger.subject, Subject::A(_))))
}

/// Whether the event a delayed ability waits for is about the object it carries: something that
/// object does, or the death of a creature it dealt damage to
/// ([`Filter::DEALT_DAMAGE_BY_CARRIED`]).
pub(in crate::check) const fn watches_carried(trigger: &crate::Trigger) -> bool {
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
pub(in crate::check) const fn counts_damage(trigger: &crate::Trigger) -> bool {
    matches!(
        trigger.event,
        TriggerEvent::DealsDamage { .. } | TriggerEvent::IsDealtDamage { .. }
    ) && matches!(trigger.subject, Subject::Carried(_))
}

/// "When this leaves the battlefield this turn".
pub(in crate::check) const fn leaves_this_turn(trigger: &crate::Trigger) -> bool {
    matches!(trigger.event, TriggerEvent::Leaves)
        && matches!(trigger.subject, Subject::This)
        && matches!(trigger.until, Some(Duration::EndOfTurn))
}

/// Whether an ability lasts "for as long as [this permanent] remains tapped", and triggers at the
/// beginning of each step of a kind until then ([`Duration::WhileSource`]).
pub(in crate::check) const fn while_source(trigger: &crate::Trigger) -> bool {
    matches!(trigger.until, Some(Duration::WhileSource(_)))
        && matches!(trigger.event, TriggerEvent::Step(_))
}

/// Whether an ability that carries what it watches may last as long as `trigger` says: this turn,
/// this combat, or "until your next turn, whenever either of those creatures deals combat damage".
pub(in crate::check) const fn carries_until(trigger: &crate::Trigger) -> bool {
    matches!(
        trigger.until,
        Some(Duration::EndOfTurn | Duration::EndOfCombat)
    ) || matches!(trigger.until, Some(Duration::UntilYourNextTurn)) && counts_damage(trigger)
}

/// Whether `trigger` is on a step and lasts "for as long as any of those cards remain exiled"
/// ([`Duration::WhileAnyCarriedExiled`]).
pub(in crate::check) const fn while_exiled(trigger: &crate::Trigger) -> bool {
    matches!(trigger.until, Some(Duration::WhileAnyCarriedExiled))
        && matches!(trigger.event, TriggerEvent::Step(_))
        && trigger.alternative.is_none()
}

/// Whether an ability is about one object it carries, an Attraction visited, and lasts "for as long
/// as that Attraction is on the battlefield" ([`Duration::WhileFirstCarriedRemains`]).
pub(in crate::check) const fn while_first_carried_remains(trigger: &crate::Trigger) -> bool {
    matches!(trigger.until, Some(Duration::WhileFirstCarriedRemains))
        && matches!(trigger.event, TriggerEvent::Visited)
        && matches!(trigger.subject, Subject::Carried(_))
        && trigger.alternative.is_none()
}

/// Whether `objects`, [`Objects::Carried`] or [`Objects::CarriedYouControl`], are what the trigger
/// of `ability` leaves it: what a delayed ability was made to carry, the attackers of "whenever
/// you attack", the creatures of "whenever one or more ... deal combat damage" or of "whenever ...
/// blocks or becomes blocked by one or more creatures", the creature that "blocks or becomes blocked
/// by a creature", the Aura or
/// Equipment that became attached, the permanents that a spell cast targets, every permanent of "whenever one
/// or more ... enter", or every card of "whenever one or more ... are put into exile". A replacement
/// that exiles a dying permanent and does something more leaves it that permanent.
pub(in crate::check) const fn carried(ability: &Ability, objects: &Objects) -> Checked {
    if matches!(objects, Objects::Carried)
        && (super::super::prevention::offers_damage(ability)
            || super::super::prevention::puts_prevented_counters(ability)
            || super::super::prevention::delays_prevented_damage(ability)
            || exiles_dying(ability)
            || super::super::regeneration::changes_the_regenerated(ability))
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

/// Whether `ability` exiles a permanent instead of having it die, and then does something more
/// ([`crate::Rewrite::ExileLinked`]).
const fn exiles_dying(ability: &Ability) -> bool {
    matches!(
        ability.replacement(),
        Some(crate::Replacement {
            rewrite: crate::Rewrite::ExileLinked,
            ..
        })
    )
}

/// Whether a trigger on cards put into exile is one `vellum_rules`' look-back matcher reads: about
/// the cards of one event together, as they leave a library, a graveyard or the battlefield, about
/// the cards of one event from any zone, about each permanent apart as it leaves the battlefield, or
/// about the permanent itself as it does. Only a library or a graveyard is "yours". True of every other trigger.
pub(super) const fn exiles_looked_back_on(trigger: &crate::Trigger) -> bool {
    const LOOKED_BACK: ZoneSet = ZoneSet::BATTLEFIELD
        .union(ZoneSet::GRAVEYARD)
        .union(ZoneSet::LIBRARY);
    // This event says itself what is exiled and by whom ([`crate::Trigger::exiled_from_hand_or_by_you`]).
    if matches!(trigger.event, TriggerEvent::ExiledFromHandOrByYou) {
        return trigger.batched
            && !trigger.delayed
            && matches!(trigger.subject, Subject::A(crate::Filter::Any))
            && matches!(trigger.whose, crate::Players::EachPlayer);
    }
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
