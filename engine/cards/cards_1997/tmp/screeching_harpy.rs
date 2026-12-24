// Generated from the card store by `just card header`: notes go below the end marker.
//! Screeching Harpy {2}{B}{B}
//! Creature — Harpy Beast, 2/2
//!
//! Flying
//! {1}{B}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 409e72213c5a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScreechingHarpy
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&regenerate(this()))])
    .card();
