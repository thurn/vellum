// Generated from the card store by `just card header`: notes go below the end marker.
//! Goldmane Griffin {3}{W}{W}
//! Creature — Griffin, 3/2
//!
//! Flying, vigilance
//! When this creature enters, you may search your library and/or graveyard for a card named Ajani,
//! Inspiring Leader, reveal it, and put it into your hand. If you search your library this way,
//! shuffle.
// End of the generated card header.
// Provisional (unread 910c88de64ed, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoldmaneGriffin
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[when_enters(&may(
        you(),
        &Effect::SearchZones {
            searcher: Players::You,
            owner: &Players::You,
            zones: &[Zone::Library, Zone::Graveyard],
            filter: Filter::Named("Ajani, Inspiring Leader"),
            count: Amount::Fixed(1),
            found: Found::RevealToHand,
            either: true,
        },
    ))])
    .wordings(&[Wording::of(0).joined(&[Join::And, Join::And])])
    .card();
