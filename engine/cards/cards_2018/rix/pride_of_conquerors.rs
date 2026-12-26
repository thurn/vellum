// Generated from the card store by `just card header`: notes go below the end marker.
//! Pride of Conquerors {1}{W}
//! Instant
//!
//! Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the
//! game.)
//! Creatures you control get +1/+1 until end of turn. If you have the city's blessing, those
//! creatures get +2/+2 until end of turn instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::PrideOfConquerors
    .keywords(Keywords::ASCEND)
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Holds(you(), PlayerDesignation::CitysBlessing),
        &modify(
            permanents(creature_you_control()),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ),
        &modify(
            permanents(creature_you_control()),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ),
    ))])
    .card();
