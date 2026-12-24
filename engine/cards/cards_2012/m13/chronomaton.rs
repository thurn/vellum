// Generated from the card store by `just card header`: notes go below the end marker.
//! Chronomaton {1}
//! Artifact Creature — Golem, 1/1
//!
//! {1}, {T}: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 335b53cb7a7d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Chronomaton
    .abilities(
        &[
            Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&add_counters(
                this(),
                CounterKind::PlusOne,
                1,
            )),
        ],
    )
    .card();
