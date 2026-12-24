// Generated from the card store by `just card header`: notes go below the end marker.
//! Canyon Vaulter {1}{W}
//! Creature — Kor Pilot, 3/1
//!
//! Whenever this creature saddles a Mount or crews a Vehicle during your main phase, that Mount or
//! Vehicle gains flying until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CanyonVaulter
    .abilities(&[
        Ability::triggered(&Trigger::saddles_or_crews(vellum_card::Subject::This))
            .triggers_while(&Condition::During {
                turn: Some(Players::You),
                point: TurnPoint::Phase(TurnPhase::Main),
            })
            .effect(&modify(
                that_card(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
