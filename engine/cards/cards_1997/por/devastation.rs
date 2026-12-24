// Generated from the card store by `just card header`: notes go below the end marker.
//! Devastation {5}{R}{R}
//! Sorcery
//!
//! Destroy all creatures and lands.
// End of the generated card header.
// Provisional (unread 0958dc6de3f8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Devastation
    .abilities(
        &[Ability::spell().effect(&destroy(permanents(Filter::AnyOf(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::LAND),
        ]))))],
    )
    .card();
