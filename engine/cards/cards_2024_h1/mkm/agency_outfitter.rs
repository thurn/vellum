// Generated from the card store by `just card header`: notes go below the end marker.
//! Agency Outfitter {4}{U}{U}
//! Creature — Sphinx Detective, 4/3
//!
//! Flying
//! When this creature enters, you may search your graveyard, hand and/or library for a card named
//! Magnifying Glass and/or a card named Thinking Cap and put them onto the battlefield. If you
//! search your library this way, shuffle.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AgencyOutfitter
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&may(
        you(),
        &Effect::SearchZones {
            searcher: Players::You,
            owner: &Players::You,
            zones: &[Zone::Graveyard, Zone::Hand, Zone::Library],
            filter: Filter::AnyOf(&[
                Filter::Named("Magnifying Glass"),
                Filter::Named("Thinking Cap"),
            ]),
            count: Amount::Fixed(2),
            found: Found::OneOfEach(PutTo::Battlefield { tapped: false }),
            either: true,
        },
    ))])
    .card();
