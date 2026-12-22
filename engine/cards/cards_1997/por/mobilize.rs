// Generated from the card store by `just card header`: notes go below the end marker.
//! Mobilize {G}
//! Sorcery
//!
//! Untap all creatures you control.
// End of the generated card header.
// Phase draft 6ea84d24855d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mobilize
    .abilities(&[
        Ability::spell().effect(&Effect::Untap(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])))),
    ])
    .card();
