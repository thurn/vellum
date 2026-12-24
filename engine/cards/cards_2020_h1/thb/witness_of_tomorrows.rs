// Generated from the card store by `just card header`: notes go below the end marker.
//! Witness of Tomorrows {4}{U}
//! Enchantment Creature — Sphinx, 3/4
//!
//! Flying
//! {3}{U}: Scry 1.
// End of the generated card header.
// Provisional (unread 3580ea115e13, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WitnessOfTomorrows
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{U}"))).effect(&scry(you(), 1))])
    .card();
