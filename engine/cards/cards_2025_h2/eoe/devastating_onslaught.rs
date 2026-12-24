// Generated from the card store by `just card header`: notes go below the end marker.
//! Devastating Onslaught {X}{X}{R}
//! Sorcery
//!
//! Create X tokens that are copies of target artifact or creature you control. Those tokens gain
//! haste until end of turn. Sacrifice them at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DevastatingOnslaught
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
                yours(),
            ])))
            .effect(&sequence(&[
                create_copies_arriving(you(), target(), Amount::X, None, &Arrival::NONE),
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
