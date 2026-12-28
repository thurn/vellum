// Generated from the card store by `just card header`: notes go below the end marker.
//! Multiversal Incursion {5}{U}{U}
//! Sorcery
//!
//! For each nontoken creature you control, create a token that's a copy of that creature, except it
//! isn't legendary.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MultiversalIncursion
    .abilities(&[Ability::spell().effect(&create_copy_except(
        you(),
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            nontoken(),
            yours(),
        ])),
        ExceptIx::new(0),
    ))])
    .excepts(&[CopyException::NOT_LEGENDARY])
    .card();
