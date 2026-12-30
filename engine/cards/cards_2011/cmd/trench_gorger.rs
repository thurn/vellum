// Generated from the card store by `just card header`: notes go below the end marker.
//! Trench Gorger {6}{U}{U}
//! Creature — Leviathan, 6/6
//!
//! Trample
//! When this creature enters, you may search your library for any number of land cards, exile them,
//! then shuffle. If you do, this creature has base power and base toughness each equal to the
//! number of cards exiled this way.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrenchGorger
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&sequence(&[
        may(
            you(),
            &Effect::Search {
                player: Players::You,
                filter: Filter::Types(Types::LAND),
                count: Amount::Fixed(u8::MAX),
                found: Found::Exile,
            },
        ),
        if_then(
            if_you_do(),
            &modify(
                this(),
                &[Modification::SetBasePt(&Amount::ThatMany, &Amount::ThatMany)],
                Duration::Indefinite,
            ),
        ),
    ]))])
    .card();
