// Generated from the card store by `just card header`: notes go below the end marker.
//! Archway Angel {5}{W}
//! Creature — Angel, 3/4
//!
//! Flying
//! When this creature enters, you gain 2 life for each Gate you control.
// End of the generated card header.
// Phase draft 8e2b56fb1e8e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchwayAngel
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&Effect::GainLife {
        player: you(),
        amount: Amount::Times(
            2,
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Gate),
                Filter::Whose(&Players::You),
            ]))),
        ),
    })])
    .card();
