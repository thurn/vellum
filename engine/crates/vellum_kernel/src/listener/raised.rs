//! The events that the rules raise only in a game with a card that listens for them.
//!
//! Implements: none. Names the events that delayed triggers and changes of control wait for.

use vellum_card::{Trigger, TriggerEvent};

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
        TriggerEvent::CombatDamageBatch | TriggerEvent::CombatDamageBatchOrBattle
    ) {
        Some(EventKind::CombatDamageBatch)
    } else if matches!(event, TriggerEvent::Blocks { .. }) {
        Some(EventKind::Block)
    } else if matches!(event, TriggerEvent::Acts(_)) {
        Some(EventKind::Acted)
    } else if matches!(
        event,
        TriggerEvent::IsDealtDamage { .. } | TriggerEvent::IsDealtDamageAtLeast(_)
    ) {
        Some(EventKind::DealtDamage)
    } else if matches!(event, TriggerEvent::PlaysFrom { lands: true, .. }) {
        Some(EventKind::Played)
    } else {
        None
    }
}

/// Whether `trigger` counts each source of the damage a recipient is dealt at one time. The
/// delayed-trigger store is offered each recipient once, so no ability that waits there may.
pub(super) const fn counts_each_source(trigger: &Trigger) -> bool {
    matches!(trigger.event, TriggerEvent::IsDealtDamage { to, .. } if to.by_source())
}
