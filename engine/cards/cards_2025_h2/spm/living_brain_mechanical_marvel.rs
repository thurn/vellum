// Generated from the card store by `just card header`: notes go below the end marker.
//! Living Brain, Mechanical Marvel {4}
//! Legendary Artifact Creature — Robot Villain, 3/3
//!
//! At the beginning of combat on your turn, target non-Equipment artifact you control becomes an
//! artifact creature with base power and toughness 3/3 until end of turn. Untap it.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LivingBrainMechanicalMarvel
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Not(&Filter::Subtype(Subtype::Equipment)),
                Filter::Types(Types::ARTIFACT),
                yours(),
            ])))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[
                        Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                        Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                    ],
                    Duration::EndOfTurn,
                ),
                Effect::Untap(target()),
            ])),
    ])
    .card();
