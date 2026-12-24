// Generated from the card store by `just card header`: notes go below the end marker.
//! Push the Limit {5}{R}{R}
//! Sorcery
//!
//! Return all Mount and Vehicle cards from your graveyard to the battlefield. Sacrifice them at the
//! beginning of the next end step.
//! Vehicles you control become artifact creatures until end of turn. Creatures you control gain
//! haste until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PushTheLimit
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            return_to_battlefield(cards_in(
                Zone::Graveyard,
                &you(),
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Mount),
                    Filter::Subtype(Subtype::Vehicle),
                ]),
            )),
            delay_with(1, those()),
            modify(
                permanents(Filter::All(&[
                    Filter::Whose(&Players::You),
                    Filter::Subtype(Subtype::Vehicle),
                ])),
                &[Modification::AddTypes(
                    Types::ARTIFACT.union(Types::CREATURE),
                )],
                Duration::EndOfTurn,
            ),
            modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card();
