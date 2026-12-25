// Generated from the card store by `just card header`: notes go below the end marker.
//! Fight to the Death {R}{W}
//! Instant
//!
//! Destroy all blocking creatures and all blocked creatures.
// End of the generated card header.
// Provisional (unread 0e9655bab6b6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FightToTheDeath
    .abilities(&[Ability::spell().effect(&destroy(Objects::And(
        &permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Blocking,
        ])),
        &permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Blocked,
        ])),
    )))])
    .card();
