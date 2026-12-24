// Generated from the card store by `just card header`: notes go below the end marker.
//! Angrath's Marauders {5}{R}{R}
//! Creature — Human Pirate, 4/4
//!
//! If a source you control would deal damage to a permanent or player, it deals double that damage
//! to that permanent or player instead.
// End of the generated card header.
// Provisional (unread 52004a227611, rulings, ui): `just set debt` says what is left to settle.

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
