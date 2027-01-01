// Generated from the card store by `just card header`: notes go below the end marker.
//! Raiyuu, Storm's Edge {2}{R}{W}
//! Legendary Creature — Human Samurai, 3/3
//!
//! First strike
//! Whenever a Samurai or Warrior you control attacks alone, untap it. If it's the first combat
//! phase of the turn, there is an additional combat phase after this phase.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const SAMURAI_OR_WARRIOR_ALONE: Trigger = Trigger::attacks_alone(
    Subject::A(Filter::AnyOf(&[
        Filter::All(&[
            Filter::Subtype(Subtype::Samurai),
            Filter::Whose(&Players::You),
        ]),
        Filter::All(&[
            Filter::Subtype(Subtype::Warrior),
            Filter::Whose(&Players::You),
        ]),
    ])),
    Players::You,
);

pub static CARD: CardDef = Printed::RaiyuuStormsEdge
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::triggered(&SAMURAI_OR_WARRIOR_ALONE).effect(&sequence(&[
            Effect::Untap(that_card()),
            if_then(
                Condition::FirstOfTurn(TurnStep::BeginningOfCombat),
                &Effect::Turn(TurnEffect::AdditionalPhases {
                    after: TurnPhase::Combat,
                    phases: &[TurnPhase::Combat],
                    only: None,
                }),
            ),
        ])),
    ])
    .card();
