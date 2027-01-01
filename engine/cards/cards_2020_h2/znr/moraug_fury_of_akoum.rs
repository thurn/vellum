// Generated from the card store by `just card header`: notes go below the end marker.
//! Moraug, Fury of Akoum {4}{R}{R}
//! Legendary Creature — Minotaur Warrior, 6/6
//!
//! Each creature you control gets +1/+0 for each time it has attacked this turn.
//! Landfall — Whenever a land you control enters, if it's your main phase, there's an additional
//! combat phase after this phase. At the beginning of that combat, untap all creatures you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LANDFALL: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::MoraugFuryOfAkoum
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(creature_you_control()),
            condition: None,
            modifications: &[Modification::plus_pt_by(
                &Amount::AttacksThisTurn(Objects::Those),
                &Amount::Fixed(0),
            )],
        }),
        Ability::triggered(&LANDFALL)
            .landfall()
            .only_if(&Condition::During {
                turn: Some(Players::You),
                point: TurnPoint::Phase(TurnPhase::Main),
            })
            .effect(&sequence(&[
                Effect::Turn(TurnEffect::AdditionalPhases {
                    after: TurnPhase::Main,
                    phases: &[TurnPhase::Combat],
                    only: None,
                }),
                delay(2),
            ])),
        Ability::triggered(&Trigger::beginning_of_that_combat())
            .effect(&Effect::Untap(permanents(creature_you_control()))),
    ])
    .card();
