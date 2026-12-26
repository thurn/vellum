// Generated from the card store by `just card header`: notes go below the end marker.
//! Time to Reflect {W}
//! Instant
//!
//! Exile target creature that blocked or was blocked by a Zombie this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TimeToReflect
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::BlockedOrBlockedByMatchingThisTurn(&Filter::Subtype(Subtype::Zombie)),
        ])))
        .effect(&exile(target()))])
    .card();
