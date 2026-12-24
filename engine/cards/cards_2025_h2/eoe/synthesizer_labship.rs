// Generated from the card store by `just card header`: notes go below the end marker.
//! Synthesizer Labship {U}
//! Artifact — Spacecraft, 4/4
//!
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 9+.)
//! 2+ | At the beginning of combat on your turn, up to one other target artifact you control
//! becomes an artifact creature with base power and toughness 2/2 and gains flying until end of
//! turn.
//! 9+ | Flying, vigilance
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SynthesizerLabship
    .abilities(&[
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<2>(&[Modification::grant(0)])),
        Ability::static_ability(&LayerSpec::stationed::<9>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
            Modification::AddKeywords(Keywords::FLYING.union(Keywords::VIGILANCE)),
        ])),
    ])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(
                &TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::ARTIFACT), yours()]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[
                    Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                    Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)),
                    Modification::AddKeywords(Keywords::FLYING),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
