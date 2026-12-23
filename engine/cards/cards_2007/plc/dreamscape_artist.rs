// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreamscape Artist {1}{U}
//! Creature — Human Spellshaper, 1/1
//!
//! {2}{U}, {T}, Discard a card, Sacrifice a land: Search your library for up to two basic land
//! cards, put them onto the battlefield, then shuffle.
// End of the generated card header.
// Phase draft 6040d023d146: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreamscapeArtist
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{U}"),
        &[
            CostPart::TAP,
            CostPart::discard(Filter::Any),
            CostPart::sacrifice(Filter::Types(Types::LAND)),
        ],
    ))
    .effect(&Effect::Search {
        player: Players::You,
        filter: Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
        ]),
        count: Amount::Fixed(2),
        found: Found::OntoBattlefield,
    })])
    .card();
