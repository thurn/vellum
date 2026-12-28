// Generated from the card store by `just card header`: notes go below the end marker.
//! Tinybones, Pocket Nuisance {2}{B}
//! Legendary Creature — Skeleton Rogue, 2/1
//!
//! When Tinybones enters, each opponent discards a card.
//! Whenever a player discards one or more cards, Tinybones deals 1 damage to each opponent.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TinybonesPocketNuisance
    .abilities(&[
        when_enters(&discard(each_opponent(), 1)),
        Ability::triggered(&Trigger::discards(Players::EachPlayer).batched())
            .effect(&deal_damage_to(each_opponent(), 1)),
    ])
    .card();
