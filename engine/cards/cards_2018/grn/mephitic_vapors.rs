// Generated from the card store by `just card header`: notes go below the end marker.
//! Mephitic Vapors {2}{B}
//! Sorcery
//!
//! All creatures get -1/-1 until end of turn.
//! Surveil 2. (Look at the top two cards of your library, then put any number of them into your
//! graveyard and the rest on top of your library in any order.)
// End of the generated card header.
// Phase draft 50f09f610d50: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MephiticVapors
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::Types(Types::CREATURE)),
            &[Modification::ModifyPt(-1, -1)],
            Duration::EndOfTurn,
        ),
        surveil(you(), 2),
    ]))])
    .card();
