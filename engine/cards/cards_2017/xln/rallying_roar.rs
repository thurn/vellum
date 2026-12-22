// Generated from the card store by `just card header`: notes go below the end marker.
//! Rallying Roar {2}{W}
//! Instant
//!
//! Creatures you control get +1/+1 until end of turn. Untap them.
// End of the generated card header.
// Phase draft 8322742483a0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RallyingRoar
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ),
        Effect::Untap(those()),
    ]))])
    .card();
