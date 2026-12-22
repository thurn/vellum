// Generated from the card store by `just card header`: notes go below the end marker.
//! Hatching Plans {1}{U}
//! Enchantment
//!
//! When this enchantment is put into a graveyard from the battlefield, draw three cards.
// End of the generated card header.
// Phase draft c675a8cd56d8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HatchingPlans
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&draw(you(), 3))])
    .card();
