// Generated from the card store by `just card header`: notes go below the end marker.
//! Flow of Knowledge {4}{U}
//! Instant
//!
//! Draw a card for each Island you control, then discard two cards.
// End of the generated card header.
// Phase draft a544656abfd3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
