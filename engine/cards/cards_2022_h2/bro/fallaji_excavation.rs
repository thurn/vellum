// Generated from the card store by `just card header`: notes go below the end marker.
//! Fallaji Excavation {3}{G}{G}
//! Sorcery
//!
//! Create three tapped Powerstone tokens. You gain 3 life. (The tokens are artifacts with "{T}: Add
//! {C}. This mana can't be spent to cast a nonartifact spell.")
// End of the generated card header.
// Phase draft cd4b72963319: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::POWERSTONE;

pub static CARD: CardDef = Printed::FallajiExcavation
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tapped_tokens(you(), &POWERSTONE, 3),
        gain_life(you(), 3),
    ]))])
    .card()
    .creating(&[&POWERSTONE]);
