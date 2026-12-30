// Generated from the card store by `just card header`: notes go below the end marker.
//! Time Beetle {1}{U}
//! Creature — Alien Insect, 1/1
//!
//! Skulk (This creature can't be blocked by creatures with greater power.)
//! Parallel Universe — Whenever this creature deals combat damage to a player, time travel. (For
//! each suspended card you own and each permanent you control with a time counter on it, you may
//! add or remove a time counter.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TimeBeetle
    .keywords(Keywords::SKULK)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&time_travel()),
    ])
    .flavor_words(&[FlavorWord::new(0, "Parallel Universe")])
    .card();
