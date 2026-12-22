// Generated from the card store by `just card header`: notes go below the end marker.
//! Angrath's Marauders {5}{R}{R}
//! Creature — Human Pirate, 4/4
//!
//! If a source you control would deal damage to a permanent or player, it deals double that damage
//! to that permanent or player instead.
// End of the generated card header.
// Phase draft 52004a227611: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngrathsMarauders
    .abilities(&[Ability::replacing(&damage_times(
        &DamageMatch {
            source: Filter::Whose(&Players::You),
            to: None,
            combat: None,
        },
        2,
    ))])
    .card();
