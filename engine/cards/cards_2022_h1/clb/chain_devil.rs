// Generated from the card store by `just card header`: notes go below the end marker.
//! Chain Devil {3}{B}
//! Creature — Devil, 4/2
//!
//! Animate Chains — When this creature enters, each player sacrifices a nontoken creature of their
//! choice.
// End of the generated card header.
// Phase draft 4319c214e9b5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChainDevil
    .abilities(&[when_enters(&sacrifice_chosen(
        each_player(),
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Not(&Filter::Token)]),
        1,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Animate Chains")])
    .card();
