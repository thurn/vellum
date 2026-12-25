// Generated from the card store by `just card header`: notes go below the end marker.
//! Boom Box {2}
//! Artifact
//!
//! {6}, {T}, Sacrifice this artifact: Destroy up to one target artifact, up to one target creature,
//! and up to one target land.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ARTIFACT_AND_CREATURE: Objects = Objects::And(&target(), &nth_target(1));
const LAND_TARGET: Objects = nth_target(2);

pub static CARD: CardDef = Printed::BoomBox
    .abilities(&[
        Ability::activated(Cost::of(mana("{6}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .targeting(&[
                TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::ARTIFACT)),
                TargetSpec::up_to_one(TargetKind::Permanent, creature()),
                TargetSpec::up_to_one(TargetKind::Permanent, land()),
            ])
            .effect(&destroy(Objects::And(&ARTIFACT_AND_CREATURE, &LAND_TARGET))),
    ])
    .card();
