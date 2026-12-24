// Generated from the card store by `just card header`: notes go below the end marker.
//! Coretapper {2}
//! Artifact Creature — Myr, 1/1
//!
//! {T}: Put a charge counter on target artifact.
//! Sacrifice this creature: Put two charge counters on target artifact.
// End of the generated card header.
// Provisional (unread 214421f77976, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Coretapper
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&add_counters(target(), CounterKind::Charge, 1)),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&add_counters(target(), CounterKind::Charge, 2)),
    ])
    .card();
