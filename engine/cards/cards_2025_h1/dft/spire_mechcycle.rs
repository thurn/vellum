// Generated from the card store by `just card header`: notes go below the end marker.
//! Spire Mechcycle {4}{R}
//! Artifact — Vehicle, 5/4
//!
//! Haste
//! Exhaust — Tap another untapped Mount or Vehicle you control: This Vehicle becomes an artifact
//! creature. Put a +1/+1 counter on it for each Mount and/or Vehicle you control other than this
//! Vehicle. (Activate each exhaust ability only once.)
//! Crew 2
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const MOUNT_OR_VEHICLE_YOU_CONTROL: Filter = Filter::All(&[
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Mount),
        Filter::Subtype(Subtype::Vehicle),
    ]),
    yours(),
]);

pub static CARD: CardDef = Printed::SpireMechcycle
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: MOUNT_OR_VEHICLE_YOU_CONTROL,
                other: true,
                measure: Measure::Count(1),
            },
        )]))
        .effect(&sequence(&[
            modify(
                this(),
                &[Modification::AddTypes(
                    Types::ARTIFACT.union(Types::CREATURE),
                )],
                Duration::Indefinite,
            ),
            Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::Count(&Objects::Other(&permanents(MOUNT_OR_VEHICLE_YOU_CONTROL))),
            },
        ]))
        .exhaust(),
        Ability::crew(2),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
