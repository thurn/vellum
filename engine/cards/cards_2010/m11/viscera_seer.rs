// Generated from the card store by `just card header`: notes go below the end marker.
//! Viscera Seer {B}
//! Creature — Vampire Wizard, 1/1
//!
//! Sacrifice a creature: Scry 1. (Look at the top card of your library. You may put that card on
//! the bottom.)
// End of the generated card header.
// Phase draft f66089ebae94: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VisceraSeer
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::CREATURE,
        ))]))
        .effect(&scry(you(), 1)),
    ])
    .card();
