// Generated from the card store by `just card header`: notes go below the end marker.
//! Drown in Sorrow {1}{B}{B}
//! Sorcery
//!
//! All creatures get -2/-2 until end of turn. Scry 1. (Look at the top card of your library. You
//! may put that card on the bottom.)
// End of the generated card header.
// Phase draft a12d0b418717: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrownInSorrow
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::Types(Types::CREATURE)),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        ),
        scry(you(), 1),
    ]))])
    .card();
