// Generated from the card store by `just card header`: notes go below the end marker.
//! Vigilant Drake {4}{U}
//! Creature — Drake, 3/3
//!
//! Flying
//! {2}{U}: Untap this creature.
// End of the generated card header.
// Phase draft 63c4cb784a6d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VigilantDrake
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{U}"))).effect(&Effect::Untap(this()))])
    .card();
