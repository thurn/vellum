// Generated from the card store by `just card header`: notes go below the end marker.
//! Jace Beleren {1}{U}{U}
//! Legendary Planeswalker — Jace, loyalty 3
//!
//! +2: Each player draws a card.
//! −1: Target player draws a card.
//! −10: Target player mills twenty cards.
// End of the generated card header.
// Provisional (unread c3fffb1000ec, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JaceBeleren
    .abilities(&[
        Ability::activated(Cost::loyalty(2)).effect(&draw(each_player(), 1)),
        Ability::activated(Cost::loyalty(-1))
            .target(&TargetSpec::player())
            .effect(&draw(target_player(), 1)),
        Ability::activated(Cost::loyalty(-10))
            .target(&TargetSpec::player())
            .effect(&mill(target_player(), 20)),
    ])
    .card();
