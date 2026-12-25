// Generated from the card store by `just card header`: notes go below the end marker.
//! You Cannot Pass! {W}
//! Instant
//!
//! Destroy target creature that blocked or was blocked by a legendary creature this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YouCannotPass
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::BlockedOrBlockedByMatchingThisTurn(&Filter::All(&[
                creature(),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ])),
        ])))
        .effect(&destroy(target()))])
    .card();
