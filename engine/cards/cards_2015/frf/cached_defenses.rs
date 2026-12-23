// Generated from the card store by `just card header`: notes go below the end marker.
//! Cached Defenses {2}{G}
//! Sorcery
//!
//! Bolster 3. (Choose a creature with the least toughness among creatures you control and put three
//! +1/+1 counters on it.)
// End of the generated card header.
// Phase draft 06e500ddb44b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CachedDefenses
    .abilities(&[Ability::spell().effect(&bolster(3))])
    .card();
