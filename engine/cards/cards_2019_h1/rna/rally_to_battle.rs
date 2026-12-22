// Generated from the card store by `just card header`: notes go below the end marker.
//! Rally to Battle {3}{W}
//! Instant
//!
//! Creatures you control get +1/+3 until end of turn. Untap them.
// End of the generated card header.
// Phase draft c90b7ab78f72: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RallyToBattle
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 3)],
            Duration::EndOfTurn,
        ),
        Effect::Untap(those()),
    ]))])
    .card();
