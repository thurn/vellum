// Generated from the card store by `just card header`: notes go below the end marker.
//! Loyal Inventor {2}{U}
//! Creature — Human Artificer, 2/3
//!
//! Vigilance
//! When this creature enters, you may search your library for an artifact card, reveal it, then
//! shuffle. Put that card into your hand if you control an Assassin. Otherwise, put that card on
//! top of your library.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoyalInventor
    .keywords(Keywords::VIGILANCE)
    .abilities(&[when_enters(&may(
        you(),
        &if_else(
            exists(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Assassin),
                yours(),
            ]))),
            &search(you(), Filter::Types(Types::ARTIFACT), Found::RevealToHand),
            &search(
                you(),
                Filter::Types(Types::ARTIFACT),
                Found::RevealOnTopAfterShuffle,
            ),
        ),
    ))])
    .card();
