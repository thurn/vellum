// Generated from the card store by `just card header`: notes go below the end marker.
//! Ureni of the Unwritten {4}{G}{U}{R}
//! Legendary Creature — Spirit Dragon, 7/7
//!
//! Flying, trample
//! Whenever Ureni enters or attacks, look at the top eight cards of your library. You may put a
//! Dragon creature card from among them onto the battlefield. Put the rest on the bottom of your
//! library in a random order.
// End of the generated card header.
// Provisional (unread 52f768c85305, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = dig_choose(
    you(),
    8,
    &Choose {
        count: 1,
        up_to: true,
        filter: Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Dragon),
        ]),
        to: PutTo::Battlefield { tapped: false },
        different: None,
    },
    LibraryRest::Bottom(LibraryOrder::Random),
);

pub static CARD: CardDef = Printed::UreniOfTheUnwritten
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        when_enters(&PAIRED_EFFECT_0),
        whenever_attacks(&PAIRED_EFFECT_0).in_paragraph_before(),
    ])
    .card();
