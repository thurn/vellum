// Generated from the card store by `just card header`: notes go below the end marker.
//! Seismic Monstrosaur {4}{R}{R}
//! Creature — Dinosaur, 6/5
//!
//! Trample
//! {2}{R}, Sacrifice a land: Draw a card.
//! Mountaincycling {2} ({2}, Discard this card: Search your library for a Mountain card, reveal it,
//! put it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (unread 7f622576ef11, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeismicMonstrosaur
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{2}{R}"),
            &[CostPart::sacrifice(Filter::Types(Types::LAND))],
        ))
        .effect(&draw(you(), 1)),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::Subtype(Subtype::Mountain)),
        ),
    ])
    .card();
