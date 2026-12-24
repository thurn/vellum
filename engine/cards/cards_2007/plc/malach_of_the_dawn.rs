// Generated from the card store by `just card header`: notes go below the end marker.
//! Malach of the Dawn {2}{W}{W}
//! Creature — Angel, 2/4
//!
//! Flying
//! {W}{W}{W}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread e2c2f9bc2111, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MalachOfTheDawn
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{W}{W}{W}"))).effect(&regenerate(this()))])
    .card();
