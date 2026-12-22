// Generated from the card store by `just card header`: notes go below the end marker.
//! Artificer's Epiphany {2}{U}
//! Instant
//!
//! Draw two cards. If you control no artifacts, discard a card.
// End of the generated card header.
// Phase draft f679b038bc96: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArtificersEpiphany
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 2),
        if_then(
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ]))),
                Comparison::Equal,
                Amount::Fixed(0),
            ),
            &discard(you(), 1),
        ),
    ]))])
    .card();
