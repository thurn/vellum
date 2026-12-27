// Generated from the card store by `just card header`: notes go below the end marker.
//! Artificer's Epiphany {2}{U}
//! Instant
//!
//! Draw two cards. If you control no artifacts, discard a card.
// End of the generated card header.
// Provisional (unread e8df2af1a096, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArtificersEpiphany
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 2),
        if_then(
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::Equal,
                Amount::Fixed(0),
            ),
            &discard(you(), 1),
        ),
    ]))])
    .card();
