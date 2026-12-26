// Generated from the card store by `just card header`: notes go below the end marker.
//! Rhystic Study {2}{U}
//! Enchantment
//!
//! Whenever an opponent casts a spell, you may draw a card unless that player pays {1}.
// End of the generated card header.
// Provisional (unread 8d2bb2c810c7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RhysticStudy
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachOpponent, Filter::Any)).effect(
            &unless_pays(&may(you(), &draw(you(), 1)), that_player(), mana("{1}")),
        ),
    ])
    .card();
