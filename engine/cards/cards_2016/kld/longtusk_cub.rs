// Generated from the card store by `just card header`: notes go below the end marker.
//! Longtusk Cub {1}{G}
//! Creature — Cat, 2/2
//!
//! Whenever this creature deals combat damage to a player, you get {E}{E} (two energy counters).
//! Pay {E}{E}: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread fd7878ff901a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::LongtuskCub
        .abilities(&[
            Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
                .effect(&add_player_counters(you(), CounterKind::Energy, 2)),
            Ability::activated(Cost::of_parts(&[CostPart::PayCounters(
                CounterKind::Energy,
                2,
            )]))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        ])
        .card();
