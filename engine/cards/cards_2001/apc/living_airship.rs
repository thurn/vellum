// Generated from the card store by `just card header`: notes go below the end marker.
//! Living Airship {3}{U}
//! Creature — Metathran, 2/3
//!
//! Flying
//! {2}{G}: Regenerate this creature.
// End of the generated card header.
// Phase draft d6f4f879f19e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LivingAirship
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{G}"))).effect(&regenerate(this()))])
    .card();
