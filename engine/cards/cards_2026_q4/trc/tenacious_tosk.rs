// Generated from the card store by `just card header`: notes go below the end marker.
//! Tenacious Tosk {3}{G}
//! Creature — Tosk Rogue, 4/4
//!
//! This creature can't be blocked by more than one creature.
//! Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread 26fc86dad751, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TenaciousTosk
    .abilities(&[
        Ability::rule_change(&blocked_by(Objects::This, BlockedBy::AtMost(1))),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
