// Generated from the card store by `just card header`: notes go below the end marker.
//! Spinal Parasite {5}
//! Artifact Creature — Insect, -1/-1
//!
//! Sunburst (This creature enters with a +1/+1 counter on it for each color of mana spent to cast
//! it.)
//! Remove two +1/+1 counters from this creature: Remove a counter from target permanent.
// End of the generated card header.
// Provisional (unread d24cdfbd92ea, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpinalParasite
    .abilities(&[
        Ability::sunburst(),
        Ability::activated(Cost::of_parts(&[CostPart::remove_n(
            CounterKind::PlusOne,
            2,
        )]))
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&remove_any_counters(target(), 1)),
    ])
    .card();
