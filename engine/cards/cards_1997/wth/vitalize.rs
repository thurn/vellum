// Generated from the card store by `just card header`: notes go below the end marker.
//! Vitalize {G}
//! Instant
//!
//! Untap all creatures you control.
// End of the generated card header.
// Phase draft c5d7e0fb58ea: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Vitalize
    .abilities(&[
        Ability::spell().effect(&Effect::Untap(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])))),
    ])
    .card();
