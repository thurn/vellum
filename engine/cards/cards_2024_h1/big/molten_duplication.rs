// Generated from the card store by `just card header`: notes go below the end marker.
//! Molten Duplication {1}{R}
//! Sorcery
//!
//! Create a token that's a copy of target artifact or creature you control, except it's an artifact
//! in addition to its other types. It gains haste until end of turn. Sacrifice it at the beginning
//! of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoltenDuplication
    .excepts(&[CopyException(&[CopyChange::AddCardTypes(Types::ARTIFACT)])])
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
                yours(),
            ])))
            .effect(&sequence(&[
                create_copy_except(you(), target(), ExceptIx::new(0)),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
                delay_with(1, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card();
