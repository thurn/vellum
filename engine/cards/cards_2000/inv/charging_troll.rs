// Generated from the card store by `just card header`: notes go below the end marker.
//! Charging Troll {2}{G}{W}
//! Creature — Troll, 3/3
//!
//! Vigilance
//! {G}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 3ee6fa7d1874, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChargingTroll
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::activated(Cost::mana(mana("{G}"))).effect(&regenerate(this()))])
    .card();
