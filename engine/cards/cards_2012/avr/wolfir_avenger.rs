// Generated from the card store by `just card header`: notes go below the end marker.
//! Wolfir Avenger {1}{G}{G}
//! Creature — Wolf Warrior, 3/3
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! {1}{G}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 0861dfe5182a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WolfirAvenger
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&regenerate(this()))])
    .card();
