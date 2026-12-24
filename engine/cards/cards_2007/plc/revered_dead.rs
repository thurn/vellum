// Generated from the card store by `just card header`: notes go below the end marker.
//! Revered Dead {1}{W}
//! Creature — Spirit Soldier, 1/1
//!
//! {W}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 77acf5686ffe, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReveredDead
    .abilities(&[Ability::activated(Cost::mana(mana("{W}"))).effect(&regenerate(this()))])
    .card();
