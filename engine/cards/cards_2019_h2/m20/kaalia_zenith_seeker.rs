// Generated from the card store by `just card header`: notes go below the end marker.
//! Kaalia, Zenith Seeker {R}{W}{B}
//! Legendary Creature — Human Cleric, 3/3
//!
//! Flying, vigilance
//! When Kaalia enters, look at the top six cards of your library. You may reveal an Angel card, a
//! Demon card, and/or a Dragon card from among them and put them into your hand. Put the rest on
//! the bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KaaliaZenithSeeker
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[when_enters(&dig(
        you(),
        6,
        Taken::OneOfEachLooked(&Filter::AnyOf(&[
            Filter::Subtype(Subtype::Angel),
            Filter::Subtype(Subtype::Demon),
            Filter::Subtype(Subtype::Dragon),
        ])),
        LibraryOrder::Random,
    ))])
    .card();
