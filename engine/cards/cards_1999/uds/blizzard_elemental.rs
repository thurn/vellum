// Generated from the card store by `just card header`: notes go below the end marker.
//! Blizzard Elemental {5}{U}{U}
//! Creature — Elemental, 5/5
//!
//! Flying
//! {3}{U}: Untap this creature.
// End of the generated card header.
// Provisional (unread 1eaff525b8fa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlizzardElemental
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{U}"))).effect(&Effect::Untap(this()))])
    .card();
