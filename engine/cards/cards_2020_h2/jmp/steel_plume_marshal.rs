// Generated from the card store by `just card header`: notes go below the end marker.
//! Steel-Plume Marshal {3}{W}{W}
//! Creature — Bird Soldier, 3/3
//!
//! Flying
//! Whenever this creature attacks, other attacking creatures you control with flying get +2/+2
//! until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SteelPlumeMarshal
    .keywords(Keywords::FLYING)
    .abilities(&[whenever_attacks(&modify(
        Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Attacking,
            Filter::Keywords(Keywords::FLYING),
        ]))),
        &[Modification::ModifyPt(2, 2)],
        Duration::EndOfTurn,
    ))])
    .wordings(&[Wording::of(0).says_others_together()])
    .card();
