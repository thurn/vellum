//! The events that the rules raise only in a game with a card that listens for them.
//!
//! Implements: none. Names the events that delayed triggers and changes of control wait for.

use vellum_card::{DealtTo, ManaEvent, PlayKind, Subject, Trigger, TriggerEvent};

use crate::event::EventKind;

/// The kind of event a `trigger` in the delayed-trigger store waits for, if the rules raise it only
/// in a game with a card that listens for it.
pub(super) const fn for_a_listener(trigger: &Trigger) -> Option<EventKind> {
    let event = &trigger.event;
    if matches!(event, TriggerEvent::ControlChanges { .. }) {
        Some(EventKind::ControlChanged)
    } else if !trigger.delayed {
        None
    } else if matches!(
        event,
        TriggerEvent::CombatDamageBatch
            | TriggerEvent::CombatDamageBatchOrBattle
            | TriggerEvent::CombatDamageToPlayersTogether(_)
            | TriggerEvent::OpponentsHitTogether
    ) {
        Some(EventKind::CombatDamageBatch)
    } else if matches!(event, TriggerEvent::Blocks { what: None }) {
        Some(EventKind::Block)
    } else if matches!(
        event,
        TriggerEvent::Blocks { what: Some(_) }
            | TriggerEvent::BecomesBlocked { .. }
            | TriggerEvent::BecomesBlockedByAtLeast(_)
            | TriggerEvent::BlocksOrBecomesBlocked { .. }
            | TriggerEvent::BlocksOrBecomesBlockedOnce
            | TriggerEvent::AttacksAndIsntBlocked
    ) {
        Some(EventKind::Blocked)
    } else if matches!(event, TriggerEvent::DiscardedByOpponent) {
        Some(if trigger.batched {
            EventKind::DiscardBatch
        } else {
            EventKind::DiscardedByOpponent
        })
    } else if matches!(
        event,
        TriggerEvent::Acts(_) | TriggerEvent::Mana(ManaEvent::ActivatesSpending(_))
    ) {
        Some(EventKind::Acted)
    } else if matches!(
        event,
        TriggerEvent::IsDealtDamage { .. } | TriggerEvent::IsDealtDamageAtLeast(_)
    ) {
        Some(EventKind::DealtDamage)
    } else if matches!(
        event,
        TriggerEvent::GainsLife | TriggerEvent::GainsLifeFromSpell(_)
    ) {
        Some(EventKind::LifeGained)
    } else if matches!(
        event,
        TriggerEvent::BecomesTapped | TriggerEvent::BecomesTappedNotAttacking | TriggerEvent::Taps
    ) {
        Some(EventKind::Tapped)
    } else if matches!(event, TriggerEvent::BecomesUntapped) {
        Some(EventKind::Untapped)
    } else if matches!(
        event,
        TriggerEvent::PutIntoGraveyard { .. } | TriggerEvent::PutIntoGraveyardFrom(_)
    ) {
        Some(EventKind::PutIntoGraveyard)
    } else if matches!(
        event,
        TriggerEvent::PlaysFrom {
            kind: PlayKind::Card | PlayKind::LandOrSpell,
            ..
        }
    ) {
        Some(EventKind::Played)
    } else if matches!(
        event,
        TriggerEvent::DealsDamage {
            at_least: Some(_),
            to: DealtTo::Anything
                | DealtTo::PlayerOrPlaneswalker
                | DealtTo::PlayerOrBattle
                | DealtTo::Permanent(_)
                | DealtTo::SoleTarget(_),
            ..
        }
    ) {
        Some(EventKind::DealtTotal)
    } else {
        None
    }
}

/// Whether `trigger`, on an event of `kind`, is about each card or permanent that a filter accepts
/// as it goes to another zone: "whenever a creature dies this turn". "Another" is said of deaths
/// alone, for which the delayed-trigger store leaves out the permanent that made the ability. "One
/// or more" are matched together, which that store does not do.
pub(super) fn watches_each_departure(trigger: &Trigger, kind: EventKind) -> bool {
    !trigger.batched
        && match trigger.subject {
            Subject::A(_) => true,
            Subject::Another(_) => kind == EventKind::Dies,
            Subject::This
            | Subject::AttachedTo
            | Subject::AttackingYouOrYourPlaneswalkers
            | Subject::Carried(_)
            | Subject::ThisOr(_) => false,
        }
}

/// Whether `trigger` is on each source that deals damage to the permanent with the ability:
/// "whenever a creature deals combat damage to [this]". The delayed-trigger store compares the
/// permanent dealt the damage with the ability's source, or with the permanent it carries, as the
/// object it was: "whenever that creature is dealt damage by an attacking creature this turn".
pub(super) const fn damages_its_source(trigger: &Trigger) -> bool {
    matches!(
        trigger.event,
        TriggerEvent::IsDealtDamage {
            to: vellum_card::DamageTaker::PermanentBySource
                | vellum_card::DamageTaker::PermanentByMatching(_),
            ..
        }
    ) && matches!(trigger.subject, Subject::This | Subject::Carried(_))
}

/// Whether `trigger` counts each source of the damage a recipient is dealt at one time. Of the
/// abilities in the delayed-trigger store, only one with a duration about its own source may
/// ([`damages_its_source`]).
pub(super) const fn counts_each_source(trigger: &Trigger) -> bool {
    matches!(trigger.event, TriggerEvent::IsDealtDamage { to, .. } if to.by_source())
}
