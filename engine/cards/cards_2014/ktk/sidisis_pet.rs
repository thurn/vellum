// Generated from the card store by `just card header`: notes go below the end marker.
//! Sidisi's Pet {3}{B}
//! Creature — Zombie Ape, 1/4
//!
//! Lifelink (Damage dealt by this creature also causes you to gain that much life.)
//! Morph {1}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Provisional (unread 40e193d8f8ff, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SidisisPet
    .keywords(Keywords::LIFELINK)
    .casting(&[CastingOption::Morph(Cost::mana(mana("{1}{B}")))])
    .card();
