// Generated from the card store by `just card header`: notes go below the end marker.
//! Forced Fruition {4}{U}{U}
//! Enchantment
//!
//! Whenever an opponent casts a spell, that player draws seven cards.
// End of the generated card header.
// Provisional (unread b98ea8b5c530, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForcedFruition
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachOpponent, Filter::Any))
            .effect(&draw(that_player(), 7)),
    ])
    .card();
