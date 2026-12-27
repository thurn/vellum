// Generated from the card store by `just card header`: notes go below the end marker.
//! Fleshwrither {2}{B}{B}
//! Creature — Horror, 3/3
//!
//! Transfigure {1}{B}{B} ({1}{B}{B}, Sacrifice this creature: Search your library for a creature
//! card with the same mana value as this creature, put that card onto the battlefield, then
//! shuffle. Transfigure only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Fleshwrither
    .abilities(&[Ability::transfigure(mana("{1}{B}{B}"))])
    .card();
