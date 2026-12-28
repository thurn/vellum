// Generated from the card store by `just card header`: notes go below the end marker.
//! Hoshi Sato, Exolinguist {4}{U}
//! Legendary Creature — Human Scientist, 3/3
//!
//! Federation — When Hoshi Sato enters, look at the top X cards of your library, where X is the
//! number of creature types among non-Borg creatures you control. Put one of them into your hand
//! and the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FEDERATION: Amount = Amount::Distinct(
    Quality::CreatureType,
    &permanents(Filter::All(&[
        creature(),
        yours(),
        Filter::Not(&Filter::Subtype(Subtype::Borg)),
    ])),
);

pub static CARD: CardDef = Printed::HoshiSatoExolinguist
    .abilities(&[when_enters(&dig_looking(
        you(),
        FEDERATION,
        taken_into_hand(1),
        LibraryRest::Bottom(LibraryOrder::Random),
    ))])
    .flavor_words(&[FlavorWord::new(0, "Federation")])
    .card();
