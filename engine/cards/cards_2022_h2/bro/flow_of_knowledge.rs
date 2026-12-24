// Generated from the card store by `just card header`: notes go below the end marker.
//! Flow of Knowledge {4}{U}
//! Instant
//!
//! Draw a card for each Island you control, then discard two cards.
// End of the generated card header.
// Provisional (unread a544656abfd3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlowOfKnowledge
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Draw {
            player: you(),
            count: Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Island),
                Filter::Whose(&Players::You),
            ]))),
        },
        discard(you(), 2),
    ]))])
    .card();
