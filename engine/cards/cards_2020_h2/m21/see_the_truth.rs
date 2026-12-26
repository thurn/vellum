// Generated from the card store by `just card header`: notes go below the end marker.
//! See the Truth {1}{U}
//! Sorcery
//!
//! Look at the top three cards of your library. Put one of those cards into your hand and the rest
//! on the bottom of your library in any order. If this spell was cast from anywhere other than your
//! hand, put each of those cards into your hand instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const NOT_FROM_HAND: Condition = Condition::Any(&[
    Condition::CastFrom(Objects::This, Zone::Graveyard),
    Condition::CastFrom(Objects::This, Zone::Exile),
    Condition::CastFrom(Objects::This, Zone::Library),
    Condition::CastFrom(Objects::This, Zone::Command),
]);

pub static CARD: CardDef = Printed::SeeTheTruth
    .abilities(&[Ability::spell().effect(&dig(
        you(),
        3,
        Taken::PutIf {
            base: 1,
            condition: &NOT_FROM_HAND,
            instead: 3,
        },
        LibraryOrder::Any,
    ))])
    .card();
