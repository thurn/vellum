// Generated from the card store by `just card header`: notes go below the end marker.
//! Grond, the Gatebreaker {3}{B}
//! Legendary Artifact — Vehicle, 5/5
//!
//! Trample
//! As long as it's your turn and you control an Army, Grond is an artifact creature.
//! Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::GrondTheGatebreaker
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::All(&[
                Condition::TurnOf(Players::You),
                Condition::Compare(
                    Amount::Count(&Objects::All {
                        zone: Zone::Battlefield,
                        filter: Filter::All(&[
                            Filter::Subtype(Subtype::Army),
                            Filter::Whose(&Players::You),
                            Filter::InZone(Zone::Battlefield),
                        ]),
                    }),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
            ])),
            modifications: &[Modification::AddTypes(
                Types::ARTIFACT.union(Types::CREATURE),
            )],
        }),
        Ability::crew(3),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It), (1, Reference::Name)])])
    .card();
