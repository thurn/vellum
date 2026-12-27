// Generated from the card store by `just card header`: notes go below the end marker.
//! End Hostilities {3}{W}{W}
//! Sorcery
//!
//! Destroy all creatures and all permanents attached to creatures.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EndHostilities
    .abilities(&[Ability::spell().effect(&destroy(Objects::And(
        &permanents(Filter::Types(Types::CREATURE)),
        &permanents(Filter::AttachedTo(&permanents(Filter::Types(
            Types::CREATURE,
        )))),
    )))])
    .card();
