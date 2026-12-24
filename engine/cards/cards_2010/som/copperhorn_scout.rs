// Generated from the card store by `just card header`: notes go below the end marker.
//! Copperhorn Scout {G}
//! Creature — Elf Scout, 1/1
//!
//! Whenever this creature attacks, untap each other creature you control.
// End of the generated card header.
// Provisional (unread ddb75cffc88f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CopperhornScout
    .abilities(&[whenever_attacks(&Effect::Untap(Objects::Other(
        &permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
    )))])
    .card();
