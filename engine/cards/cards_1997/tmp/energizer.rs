// Generated from the card store by `just card header`: notes go below the end marker.
//! Energizer {4}
//! Artifact Creature — Juggernaut, 2/2
//!
//! {2}, {T}: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 8671a5a7b331, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Energizer
    .abilities(
        &[
            Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&add_counters(
                this(),
                CounterKind::PlusOne,
                1,
            )),
        ],
    )
    .card();
