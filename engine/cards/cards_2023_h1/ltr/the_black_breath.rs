// Generated from the card store by `just card header`: notes go below the end marker.
//! The Black Breath {2}{B}
//! Sorcery
//!
//! Creatures your opponents control get -1/-1 until end of turn. The Ring tempts you.
// End of the generated card header.
// Provisional (unread 12dd928c3101, rulings, ui): `just set debt` says what is left to settle.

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
