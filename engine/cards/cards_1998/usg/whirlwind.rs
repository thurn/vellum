// Generated from the card store by `just card header`: notes go below the end marker.
//! Whirlwind {2}{G}{G}
//! Sorcery
//!
//! Destroy all creatures with flying.
// End of the generated card header.
// Phase draft dd3ffe001a45: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Whirlwind
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Keywords(Keywords::FLYING),
    ]))))])
    .card();
