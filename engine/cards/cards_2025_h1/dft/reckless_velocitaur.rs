// Generated from the card store by `just card header`: notes go below the end marker.
//! Reckless Velocitaur {3}{R}
//! Creature — Minotaur Pilot, 3/3
//!
//! Whenever this creature saddles a Mount or crews a Vehicle during your main phase, that Mount or
//! Vehicle gets +2/+0 and gains trample until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RecklessVelocitaur
    .abilities(&[
        Ability::triggered(&Trigger::saddles_or_crews(vellum_card::Subject::This))
            .triggers_while(&Condition::During {
                turn: Some(Players::You),
                point: TurnPoint::Phase(TurnPhase::Main),
            })
            .effect(&modify(
                that_card(),
                &[
                    Modification::ModifyPt(2, 0),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
