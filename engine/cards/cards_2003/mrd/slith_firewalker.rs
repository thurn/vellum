// Generated from the card store by `just card header`: notes go below the end marker.
//! Slith Firewalker {R}{R}
//! Creature — Slith, 1/1
//!
//! Haste
//! Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread e00d0a2c45d1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlithFirewalker
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
