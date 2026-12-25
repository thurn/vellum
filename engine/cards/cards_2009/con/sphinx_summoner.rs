// Generated from the card store by `just card header`: notes go below the end marker.
//! Sphinx Summoner {3}{U}{B}
//! Artifact Creature — Sphinx, 3/3
//!
//! Flying
//! When this creature enters, you may search your library for an artifact creature card, reveal it,
//! put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread b3f021846301, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SphinxSummoner
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&may(
        you(),
        &search(
            you(),
            Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
            Found::RevealToHand,
        ),
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
