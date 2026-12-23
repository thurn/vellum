// Generated from the card store by `just card header`: notes go below the end marker.
//! Zealous Display {2}{W}
//! Instant
//!
//! Creatures you control get +2/+0 until end of turn. If it's not your turn, untap those creatures.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOURS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::ZealousDisplay
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(YOURS, &[Modification::ModifyPt(2, 0)], Duration::EndOfTurn),
        if_then(
            Condition::Not(&Condition::TurnOf(Players::You)),
            &Effect::Untap(those()),
        ),
    ]))])
    .card();
