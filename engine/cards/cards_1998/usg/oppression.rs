// Generated from the card store by `just card header`: notes go below the end marker.
//! Oppression {1}{B}{B}
//! Enchantment
//!
//! Whenever a player casts a spell, that player discards a card.
// End of the generated card header.
// Provisional (unread 3475520682a7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Oppression
    .abilities(&[
        Ability::triggered(&Trigger::casts(each_player(), Filter::Any))
            .effect(&discard(that_player(), 1)),
    ])
    .card();
