// Generated from the card store by `just card header`: notes go below the end marker.
//! Back to Nature {1}{G}
//! Instant
//!
//! Destroy all enchantments.
// End of the generated card header.
// Phase draft 7d9832ca86e2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BackToNature
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::Types(Types::ENCHANTMENT))))])
    .card();
