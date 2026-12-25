// Generated from the card store by `just card header`: notes go below the end marker.
//! Mage Hunters' Onslaught {2}{B}{B}
//! Sorcery
//!
//! Destroy target creature or planeswalker.
//! Whenever a creature blocks this turn, its controller loses 1 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::MageHuntersOnslaught
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            ))
            .effect(&sequence(&[destroy(target()), grant_trigger(1)])),
        Ability::triggered(
            &Trigger::of(TriggerEvent::Blocks { what: None }, Subject::A(creature()))
                .until(Duration::EndOfTurn),
        )
        .effect(&lose_life(Players::ControllerOf(Objects::TriggeredOn), 1)),
    ])
    .card();
