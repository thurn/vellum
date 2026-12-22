// Generated from the card store by `just card header`: notes go below the end marker.
//! The Black Breath {2}{B}
//! Sorcery
//!
//! Creatures your opponents control get -1/-1 until end of turn. The Ring tempts you.
// End of the generated card header.
// Phase draft 12dd928c3101: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheBlackBreath
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            &[Modification::ModifyPt(-1, -1)],
            Duration::EndOfTurn,
        ),
        ring_tempts(you()),
    ]))])
    .card()
    .creating(&[
        crate::designations::RING_LEVELS[0],
        crate::designations::RING_LEVELS[1],
        crate::designations::RING_LEVELS[2],
        crate::designations::RING_LEVELS[3],
    ]);
