// Generated from the card store by `just card header`: notes go below the end marker.
//! Eron the Relentless {3}{R}{R}
//! Legendary Creature — Human Rogue, 5/2
//!
//! Haste
//! {R}{R}{R}: Regenerate Eron.
// End of the generated card header.
// Phase draft d35d56616da7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EronTheRelentless
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::activated(Cost::mana(mana("{R}{R}{R}"))).effect(&regenerate(this()))])
    .card();
