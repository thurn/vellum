// Generated from the card store by `just card header`: notes go below the end marker.
//! Viscerid Drone {1}{U}
//! Creature — Homarid Drone, 1/2
//!
//! {T}, Sacrifice a creature and a Swamp: Destroy target nonartifact creature. It can't be
//! regenerated.
//! {T}, Sacrifice a creature and a snow Swamp: Destroy target creature. It can't be regenerated.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VisceridDrone
    .abilities(&[
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice_one_of_each(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Swamp),
            ]),
        ]))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Types(Types::ARTIFACT)),
            ]),
        ))
        .effect(&destroy_without_regeneration(target())),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice_one_of_each(&[
                Filter::Types(Types::CREATURE),
                Filter::All(&[
                    Filter::Subtype(Subtype::Swamp),
                    Filter::Supertypes(Supertypes::SNOW),
                ]),
            ]),
        ]))
        .target(&TargetSpec::creature())
        .effect(&destroy_without_regeneration(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
