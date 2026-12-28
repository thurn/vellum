// Generated from the card store by `just card header`: notes go below the end marker.
//! Sandstone Deadfall {3}
//! Artifact
//!
//! {T}, Sacrifice two lands and this artifact: Destroy target attacking creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SandstoneDeadfall
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice_n(Filter::Types(Types::LAND), 2),
        CostPart::SACRIFICE,
    ]))
    .target(&TargetSpec::permanent(Filter::All(&[
        creature(),
        Filter::Attacking,
    ])))
    .effect(&destroy(target()))])
    .card();
