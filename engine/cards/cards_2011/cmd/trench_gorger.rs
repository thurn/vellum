// Generated from the card store by `just card header`: notes go below the end marker.
//! Trench Gorger {6}{U}{U}
//! Creature — Leviathan, 6/6
//!
//! Trample
//! When this creature enters, you may search your library for any number of land cards, exile them,
//! then shuffle. If you do, this creature has base power and base toughness each equal to the
//! number of cards exiled this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrenchGorger
    .keywords(Keywords::TRAMPLE)
    // A search that exiles nothing was still done, so the size is set inside the option.
    .abilities(&[when_enters(&may(
        you(),
        &sequence(&[
            Effect::Search {
                player: Players::You,
                filter: Filter::Types(Types::LAND),
                count: Amount::Fixed(u8::MAX),
                found: Found::Exile,
            },
            modify(
                this(),
                &[Modification::SetBasePt(
                    &Amount::ThatMany,
                    &Amount::ThatMany,
                )],
                Duration::Indefinite,
            ),
        ]),
    ))])
    .card();
