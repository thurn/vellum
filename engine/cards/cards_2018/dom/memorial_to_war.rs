// Generated from the card store by `just card header`: notes go below the end marker.
//! Memorial to War
//! Land
//!
//! This land enters tapped.
//! {T}: Add {R}.
//! {4}{R}, {T}, Sacrifice this land: Destroy target land.
// End of the generated card header.
// Phase draft 69a3c4a419a8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MemorialToWar
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::activated(Cost::of(
            mana("{4}{R}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&destroy(target())),
    ])
    .card();
