// Generated from the card store by `just card header`: notes go below the end marker.
//! Filigree Angel {5}{W}{W}{U}
//! Artifact Creature — Angel, 4/4
//!
//! Flying
//! When this creature enters, you gain 3 life for each artifact you control.
// End of the generated card header.
// Phase draft f31f5be4e4aa: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FiligreeAngel
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&Effect::GainLife {
        player: you(),
        amount: Amount::Times(
            3,
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ]))),
        ),
    })])
    .card();
