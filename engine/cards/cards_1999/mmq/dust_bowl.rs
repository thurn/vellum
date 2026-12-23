// Generated from the card store by `just card header`: notes go below the end marker.
//! Dust Bowl
//! Land
//!
//! {T}: Add {C}.
//! {3}, {T}, Sacrifice a land: Destroy target nonbasic land.
// End of the generated card header.
// Phase draft 42021128ea20: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DustBowl
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(
            mana("{3}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Types(Types::LAND)),
            ],
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
            ]),
        ))
        .effect(&destroy(target())),
    ])
    .card();
