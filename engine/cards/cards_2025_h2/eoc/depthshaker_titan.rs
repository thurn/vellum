// Generated from the card store by `just card header`: notes go below the end marker.
//! Depthshaker Titan {5}{R}{R}
//! Artifact Creature — Robot, 5/5
//!
//! When this creature enters, any number of target noncreature artifacts you control become 3/3
//! artifact creatures. Sacrifice them at the beginning of the next end step.
//! Each artifact creature you control has melee, trample, and haste. (Whenever a creature with
//! melee attacks, it gets +1/+1 until end of turn for each opponent you attacked this combat.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DepthshakerTitan
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to(
                u8::MAX,
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Not(&Filter::Types(Types::CREATURE)),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[
                        Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                        Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                    ],
                    Duration::Indefinite,
                ),
                delay_with(2, target()),
            ])),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[
                Modification::grant(0),
                Modification::AddKeywords(Keywords::TRAMPLE.union(Keywords::HASTE)),
            ],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .grants(&[Ability::MELEE])
    .card();
