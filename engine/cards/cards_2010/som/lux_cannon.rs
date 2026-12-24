// Generated from the card store by `just card header`: notes go below the end marker.
//! Lux Cannon {4}
//! Artifact
//!
//! {T}: Put a charge counter on this artifact.
//! {T}, Remove three charge counters from this artifact: Destroy target permanent.
// End of the generated card header.
// Provisional (unread 4046df208371, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LuxCannon
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&add_counters(this(), CounterKind::Charge, 1)),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::remove_n(CounterKind::Charge, 3),
        ]))
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&destroy(target())),
    ])
    .card();
