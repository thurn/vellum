// Generated from the card store by `just card header`: notes go below the end marker.
//! Alacrian Armory {3}{W}
//! Artifact
//!
//! Creatures you control get +0/+1 and have vigilance.
//! At the beginning of combat on your turn, choose up to one target Mount or Vehicle you control.
//! Until end of turn, that permanent becomes saddled if it's a Mount and becomes an artifact
//! creature if it's a Vehicle.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlacrianArmory
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[
                Modification::ModifyPt(0, 1),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        }),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Mount),
                        Filter::Subtype(Subtype::Vehicle),
                    ]),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&sequence(&[
                if_then(
                    Condition::Is(target(), Filter::Subtype(Subtype::Mount)),
                    &Effect::Keyword(&KeywordEffect::Designation(
                        DesignationEffect::BecomeSaddled(target()),
                    )),
                ),
                if_then(
                    Condition::Is(target(), Filter::Subtype(Subtype::Vehicle)),
                    &modify(
                        target(),
                        &[Modification::AddTypes(
                            Types::ARTIFACT.union(Types::CREATURE),
                        )],
                        Duration::EndOfTurn,
                    ),
                ),
            ])),
    ])
    .card();
