// Generated from the card store by `just card header`: notes go below the end marker.
//! Dictate of the Twin Gods {3}{R}{R}
//! Enchantment
//!
//! Flash
//! If a source would deal damage to a permanent or player, it deals double that damage to that
//! permanent or player instead.
// End of the generated card header.
// Phase draft 3678d73ca730: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DictateOfTheTwinGods
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::replacing(&Replacement::multiplies_damage(2))])
    .card();
