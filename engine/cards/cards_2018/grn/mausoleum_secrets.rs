// Generated from the card store by `just card header`: notes go below the end marker.
//! Mausoleum Secrets {1}{B}
//! Instant
//!
//! Undergrowth — Search your library for a black card with mana value less than or equal to the
//! number of creature cards in your graveyard, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 9c4a660af352, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MausoleumSecrets
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::All(&[
            Filter::stat(
                Stat::ManaValue,
                Comparison::AtMost,
                StatValue::Amount(&Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                ))),
            ),
            Filter::Colors(Colors::BLACK),
        ]),
        Found::RevealToHand,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Undergrowth")])
    .card();
