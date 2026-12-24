// Generated from the card store by `just card header`: notes go below the end marker.
//! Filigree Angel {5}{W}{W}{U}
//! Artifact Creature — Angel, 4/4
//!
//! Flying
//! When this creature enters, you gain 3 life for each artifact you control.
// End of the generated card header.
// Provisional (unread f31f5be4e4aa, rulings, ui): `just set debt` says what is left to settle.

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
