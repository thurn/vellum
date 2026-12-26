// Generated from the card store by `just card header`: notes go below the end marker.
//! Precognitive Perception {3}{U}{U}
//! Instant
//!
//! Draw three cards.
//! Addendum — If you cast this spell during your main phase, instead scry 3, then draw three cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ADDENDUM: Condition = Condition::AsCast(&Condition::During {
    turn: Some(Players::You),
    point: TurnPoint::Phase(TurnPhase::Main),
});

pub static CARD: CardDef = Printed::PrecognitivePerception
    .abilities(&[Ability::spell().effect(&if_else(
        ADDENDUM,
        &sequence(&[scry(you(), 3), draw(you(), 3)]),
        &draw(you(), 3),
    ))])
    .flavor_words(&[FlavorWord::instead_if(0, "Addendum")])
    .card();
