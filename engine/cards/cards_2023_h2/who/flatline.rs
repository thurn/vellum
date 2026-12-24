// Generated from the card store by `just card header`: notes go below the end marker.
//! Flatline {2}{U}
//! Instant
//!
//! Creatures your opponents control have base power and toughness 0/1 until end of turn.
// End of the generated card header.
// Phase draft 52bc276529fb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Flatline
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ])),
        &[Modification::SetBasePt(
            &Amount::Fixed(0),
            &Amount::Fixed(1),
        )],
        Duration::EndOfTurn,
    ))])
    .card();
