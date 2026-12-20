// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon Blood {3}
//! Artifact
//!
//! {3}, {T}: Put a +1/+1 counter on target creature.
// End of the generated card header.
// Phase draft c2b75e6bcaf4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonBlood
    .abilities(
        &[Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1))],
    )
    .card();
