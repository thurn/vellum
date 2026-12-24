// Generated from the card store by `just card header`: notes go below the end marker.
//! Eron the Relentless {3}{R}{R}
//! Legendary Creature — Human Rogue, 5/2
//!
//! Haste
//! {R}{R}{R}: Regenerate Eron.
// End of the generated card header.
// Provisional (unread d35d56616da7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EronTheRelentless
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::activated(Cost::mana(mana("{R}{R}{R}"))).effect(&regenerate(this()))])
    .card();
