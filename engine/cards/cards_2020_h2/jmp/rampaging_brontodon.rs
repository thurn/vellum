// Generated from the card store by `just card header`: notes go below the end marker.
//! Rampaging Brontodon {5}{G}{G}
//! Creature — Dinosaur, 7/7
//!
//! Trample
//! Whenever this creature attacks, it gets +1/+1 until end of turn for each land you control.
// End of the generated card header.
// Phase draft ea3879b60d47: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RampagingBrontodon
    .keywords(Keywords::TRAMPLE)
    .abilities(&[whenever_attacks(&modify(
        this(),
        &[Modification::plus_pt_by(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))),
        )],
        Duration::EndOfTurn,
    ))])
    .card();
