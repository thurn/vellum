// Generated from the card store by `just card header`: notes go below the end marker.
//! Executioner's Capsule {B}
//! Artifact
//!
//! {1}{B}, {T}, Sacrifice this artifact: Destroy target nonblack creature.
// End of the generated card header.
// Phase draft e9a07458cef4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExecutionersCapsule
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{B}"),
        &[CostPart::TAP, CostPart::SACRIFICE],
    ))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Colors(Colors::BLACK)),
        ]),
    ))
    .effect(&destroy(target()))])
    .card();
