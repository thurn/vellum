// Generated from the card store by `just card header`: notes go below the end marker.
//! Drudge Reavers {3}{B}
//! Creature — Skeleton, 2/1
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! {B}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 15f4f60d3adb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrudgeReavers
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this()))])
    .card();
