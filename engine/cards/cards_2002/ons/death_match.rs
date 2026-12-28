// Generated from the card store by `just card header`: notes go below the end marker.
//! Death Match {3}{B}
//! Enchantment
//!
//! Whenever a creature enters, that creature's controller may have target creature of their choice
//! get -3/-3 until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

static A_CREATURE_ENTERS: Trigger = Trigger::of(TriggerEvent::Enters, Subject::A(creature()));

pub static CARD: CardDef = Printed::DeathMatch
    .abilities(&[Ability::triggered(&A_CREATURE_ENTERS)
        .target(&TargetSpec::creature().of_its_controllers_choice())
        .effect(&may(
            Players::ControllerOf(Objects::TriggeredOn),
            &modify(
                target(),
                &[Modification::ModifyPt(-3, -3)],
                Duration::EndOfTurn,
            ),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MATCH: &str = Card::DeathMatch;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "The controller of the creature that enters chooses the target and whether to shrink it",
    )
    .at(2, P1, TurnStep::PrecombatMain)
    .battlefield(P0, &[MATCH, Prop::Vanilla])
    .battlefield(P1, &[Card::Forest, Card::Forest])
    .hand(P1, &[Prop::GreenCreature])
    .actions(&[
        THEM.casts(Prop::GreenCreature),
        Resolve,
        THEM.targets(Prop::Vanilla),
        Resolve,
        THEM.yes(),
        ME.controls(Prop::Vanilla, 0),
        THEM.controls(Prop::GreenCreature, 1),
    ])];
}
