// Generated from the card store by `just card header`: notes go below the end marker.
//! Wolfir Avenger {1}{G}{G}
//! Creature — Wolf Warrior, 3/3
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! {1}{G}: Regenerate this creature.
// End of the generated card header.
// Phase draft 0861dfe5182a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WolfirAvenger
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&regenerate(this()))])
    .card();
