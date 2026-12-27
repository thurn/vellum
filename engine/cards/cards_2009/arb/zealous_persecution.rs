// Generated from the card store by `just card header`: notes go below the end marker.
//! Zealous Persecution {W}{B}
//! Instant
//!
//! Until end of turn, creatures you control get +1/+1 and creatures your opponents control get
//! -1/-1.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZealousPersecution
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(creature_you_control()),
            &[Modification::ModifyPt(1, 1)],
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
