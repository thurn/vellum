// Generated from the card store by `just card header`: notes go below the end marker.
//! Amulet of Unmaking {5}
//! Artifact
//!
//! {5}, {T}, Exile this artifact: Exile target artifact, creature, or land. Activate only as a
//! sorcery.
// End of the generated card header.
// Phase draft 930cef3082ab: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AmuletOfUnmaking
    .abilities(&[Ability::activated(Cost::of(
        mana("{5}"),
        &[CostPart::TAP, CostPart::This(CostAction::Exile)],
    ))
    .as_a_sorcery()
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::LAND),
        ]),
    ))
    .effect(&exile(target()))])
    .card();
