// Generated from the card store by `just card header`: notes go below the end marker.
//! Bolg, Erebor's Reckoning {4}{B}{R}
//! Legendary Creature — Goblin Soldier, 6/6
//!
//! Trample
//! At the beginning of each combat, other Goblins and Orcs you control get +2/+2 until end of turn.
//! Creatures your opponents control get -1/-1 until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BolgEreborsReckoning
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::step(
        TurnStep::BeginningOfCombat,
        Players::EachPlayer,
    ))
    .effect(&sequence(&[
        modify(
            Objects::Other(&permanents(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Goblin),
                    Filter::Subtype(Subtype::Orc),
                ]),
                Filter::Whose(&Players::You),
            ]))),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ),
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            &[Modification::ModifyPt(-1, -1)],
            Duration::EndOfTurn,
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
