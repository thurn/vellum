// Generated from the card store by `just card header`: notes go below the end marker.
//! Pandemonium {3}{R}
//! Enchantment
//!
//! Whenever a creature enters, that creature's controller may have it deal damage equal to its
//! power to any target of their choice.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{SpecIx, Subject, TriggerEvent};

static A_CREATURE_ENTERS: Trigger = Trigger::of(TriggerEvent::Enters, Subject::A(creature()));

static ANY_TARGET: Recipients = Recipients::target(SpecIx::new(0));

pub static CARD: CardDef = Printed::Pandemonium
    .abilities(&[Ability::triggered(&A_CREATURE_ENTERS)
        .target(&TargetSpec::any_target().of_its_controllers_choice())
        .effect(&may(
            Players::ControllerOf(Objects::TriggeredOn),
            &damage_from(
                Objects::TriggeredOn,
                &ANY_TARGET,
                Amount::Power(Objects::TriggeredOn),
            ),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PANDEMONIUM: &str = Card::Pandemonium;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "The controller of the creature that enters may have it damage a player they choose",
    )
    .at(2, P1, TurnStep::PrecombatMain)
    .battlefield(P0, &[PANDEMONIUM])
    .battlefield(P1, &[Card::Forest, Card::Forest])
    .hand(P1, &[Prop::GreenCreature])
    .actions(&[
        THEM.casts(Prop::GreenCreature),
        Resolve,
        THEM.targets_player(ME),
        Resolve,
        THEM.yes(),
        ME.life(18),
    ])];
}
