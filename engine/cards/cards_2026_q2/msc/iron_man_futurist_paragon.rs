// Generated from the card store by `just card header`: notes go below the end marker.
//! Iron Man, Futurist Paragon {4}{U}{U}
//! Legendary Artifact Creature — Human Hero, 5/5
//!
//! Flying
//! At the beginning of combat on your turn, target artifact or creature becomes an artifact
//! creature with base power and toughness 5/5 and gains flying.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IronManFuturistParagon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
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
                    Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
                    Modification::AddKeywords(Keywords::FLYING),
                    Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                ],
                Duration::Indefinite,
            )),
    ])
    .card();
