// Generated from the card store by `just card header`: notes go below the end marker.
//! Extruder {4}
//! Artifact Creature — Juggernaut, 4/3
//!
//! Echo {4} (At the beginning of your upkeep, if this came under your control since the beginning
//! of your last upkeep, sacrifice it unless you pay its echo cost.)
//! Sacrifice an artifact: Put a +1/+1 counter on target creature.
// End of the generated card header.
// Provisional (unread 062749b4ef0c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Extruder
    .abilities(&[
        Ability::echo(mana("{4}")),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::ARTIFACT,
        ))]))
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
