//! The game facts that what an ability triggers on reads.
//!
//! Implements: none. Finds the state a game's triggers read.

use vellum_card::{Act, DamageTaker, Draws, Filter, Subject, Trigger, TriggerEvent};

use crate::table::capability::{Capabilities, Capability};

/// What a trigger on draws counts: the cards drawn this turn, or in the draw step.
pub(super) fn draw_facts(trigger: &Trigger) -> Capabilities {
    if let TriggerEvent::Draws(draws) = trigger.event {
        match draws {
            Draws::ExceptFirstInDrawStep => return Capability::DrewInDrawStep.bit(),
            Draws::Nth(_) | Draws::FirstTo(_) => return Capability::CardsDrawn.bit(),
            Draws::Each => {}
        }
    }
    Capabilities::NONE
}

/// Whether `trigger` asks what a source of damage is, so that one which has left is matched by
/// its last-known information. "This creature" and "enchanted creature" name a permanent that
/// must still be there, and "a source" is any, unless the ability acts on the source's
/// controller.
pub(super) fn reads_damage_source(trigger: &Trigger) -> bool {
    let of_source = matches!(
        trigger.event,
        TriggerEvent::DealsDamage { .. }
            | TriggerEvent::IsDealtDamage {
                to: DamageTaker::PlayerBySource | DamageTaker::PlayerOrPermanentBySource,
                ..
            }
    );
    let names_its_controller = matches!(
        trigger.event,
        TriggerEvent::IsDealtDamage { to, .. } if to.names_the_sources_controller()
    );
    names_its_controller
        || of_source
            && matches!(
                trigger.subject,
                Subject::A(filter) | Subject::Another(filter) | Subject::ThisOr(filter)
                    if filter != Filter::Any
            )
}

/// What an ability that triggers on other abilities reads: that they trigger, or that a player
/// activates them.
pub(super) fn abilities_watched(event: TriggerEvent) -> Capabilities {
    let activations = matches!(event, TriggerEvent::Acts(acts)
        if acts.has(Act::ActivatesAbility) || acts.has(Act::ActivatesLoyalty));
    Capabilities::when(
        matches!(event, TriggerEvent::AbilityTriggers { .. }),
        Capability::AbilityTriggers,
    ) | Capabilities::when(activations, Capability::WatchesActivations)
}
