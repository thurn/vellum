// Generated from the card store by `just card header`: notes go below the end marker.
//! Hydrolash {2}{U}
//! Instant
//!
//! Attacking creatures get -2/-0 until end of turn.
//! Draw a card.
// End of the generated card header.
// Phase draft 96d0e50e51b9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Hydrolash
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
            ])),
            &[Modification::ModifyPt(-2, 0)],
            Duration::EndOfTurn,
        ),
        draw(you(), 1),
    ]))])
    .card();
