// Generated from the card store by `just card header`: notes go below the end marker.
//! Memory Erosion {1}{U}{U}
//! Enchantment
//!
//! Whenever an opponent casts a spell, that player mills two cards.
// End of the generated card header.
// Provisional (unread d1467f657f54, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MemoryErosion
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachOpponent, Filter::Any))
            .effect(&mill(that_player(), 2)),
    ])
    .card();
