// Generated from the card store by `just card header`: notes go below the end marker.
//! Voyager Glidecar {W}
//! Artifact — Vehicle, 2/3
//!
//! When this Vehicle enters, scry 1.
//! Tap three other untapped creatures you control: Until end of turn, this Vehicle becomes an
//! artifact creature and gains flying. Put a +1/+1 counter on it.
//! Crew 1
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoyagerGlidecar
    .abilities(&[
        when_enters(&scry(you(), 1)),
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: creature_you_control(),
                other: true,
                measure: Measure::Count(3),
            },
        )]))
        .effect(&sequence(&[
            modify(
                this(),
                &[
                    Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                    Modification::AddKeywords(Keywords::FLYING),
                ],
                Duration::EndOfTurn,
            ),
            add_counters(this(), CounterKind::PlusOne, 1),
        ])),
        Ability::crew(1),
    ])
    .card();
