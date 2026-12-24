// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunderhead Gunner {4}{R}
//! Creature — Shark Pirate, 4/5
//!
//! Reach
//! Discard a card: Draw a card. Activate only as a sorcery and only once each turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThunderheadGunner
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)]))
            .once_each_turn()
            .as_a_sorcery()
            .effect(&draw(you(), 1)),
    ])
    .card();
