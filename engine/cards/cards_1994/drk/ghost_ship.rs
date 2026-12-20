// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghost Ship {2}{U}{U}
//! Creature — Spirit, 2/4
//!
//! Flying
//! {U}{U}{U}: Regenerate this creature.
// End of the generated card header.
// Phase draft 72aac7ebaa41: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhostShip
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{U}{U}{U}"))).effect(&regenerate(this()))])
    .card();
