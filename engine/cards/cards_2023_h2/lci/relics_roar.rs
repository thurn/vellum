// Generated from the card store by `just card header`: notes go below the end marker.
//! Relic's Roar {U}
//! Instant
//!
//! Until end of turn, target artifact or creature becomes a Dinosaur artifact creature with base
//! power and toughness 4/3 in addition to its other types.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RelicsRoar
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(3)),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::AddSubtype(Subtype::Dinosaur),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
