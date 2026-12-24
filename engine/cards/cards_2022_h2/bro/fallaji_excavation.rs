// Generated from the card store by `just card header`: notes go below the end marker.
//! Fallaji Excavation {3}{G}{G}
//! Sorcery
//!
//! Create three tapped Powerstone tokens. You gain 3 life. (The tokens are artifacts with "{T}: Add
//! {C}. This mana can't be spent to cast a nonartifact spell.")
// End of the generated card header.
// Provisional (unread cd4b72963319, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::POWERSTONE;

pub static CARD: CardDef = Printed::FallajiExcavation
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tapped_tokens(you(), &POWERSTONE, 3),
        gain_life(you(), 3),
    ]))])
    .card()
    .creating(&[&POWERSTONE]);
