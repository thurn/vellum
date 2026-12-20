// Generated from the card store by `just card header`: notes go below the end marker.
//! Gnarled Effigy {4}
//! Artifact
//!
//! {4}, {T}: Put a -1/-1 counter on target creature.
// End of the generated card header.
// Phase draft 4d55fea75797: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GnarledEffigy
    .abilities(
        &[Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::MinusOne, 1))],
    )
    .card();
